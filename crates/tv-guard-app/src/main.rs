mod app;

use tvg_domain::config;
use tvg_infra_actuators::single_instance;
use tvg_infra_camera::camera;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser)]
#[command(name = "tv-guard", version, about = "儿童看电视距离守护系统")]
struct Cli {
    #[command(subcommand)]
    command: Option<CliCommand>,
}

#[derive(Subcommand)]
enum CliCommand {
    /// 前台运行（调试用）
    Run {
        #[arg(short, long, default_value = "config.toml")]
        config: PathBuf,
    },
    /// 枚举摄像头，可选抓取一帧
    ProbeCamera {
        #[arg(long, default_value_t = 0)]
        index: u32,
        #[arg(long)]
        grab: Option<PathBuf>,
    },
    /// 安装为当前用户登录时隐藏启动（计划任务优先，失败回退启动文件夹）
    InstallStartup {
        #[arg(short, long, default_value = "config.toml")]
        config: PathBuf,
    },
    /// 删除登录启动计划任务
    UninstallStartup,
    /// 安装为 Windows 服务（需要管理员）
    InstallService {
        #[arg(short, long, default_value = "config.toml")]
        config: PathBuf,
    },
    /// 卸载 Windows 服务（需要管理员）
    UninstallService,
    /// 作为 Windows 服务入口运行（由 SCM 调用）
    Service {
        #[arg(short, long, default_value = "config.toml")]
        config: PathBuf,
    },
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let needs_single_instance = matches!(
        &cli.command,
        None | Some(CliCommand::Run { .. }) | Some(CliCommand::Service { .. })
    );
    let _single_instance = if needs_single_instance {
        Some(single_instance::SingleInstance::acquire(
            r"Global\tv-guard",
        )?)
    } else {
        None
    };
    match cli.command.unwrap_or(CliCommand::Run {
        config: PathBuf::from("config.toml"),
    }) {
        CliCommand::Run { config } => app::run(config).await,
        CliCommand::ProbeCamera { index, grab } => probe_camera(index, grab),
        CliCommand::InstallStartup { config } => install_startup(config),
        CliCommand::UninstallStartup => uninstall_startup(),
        CliCommand::InstallService { config } => install_service(config),
        CliCommand::UninstallService => uninstall_service(),
        CliCommand::Service { config } => {
            #[cfg(windows)]
            {
                tvg_infra_actuators::service::run_service(config, |cfg, rx| {
                    app::run_with_shutdown(cfg, Some(rx))
                })
            }
            #[cfg(not(windows))]
            {
                let _ = config;
                bail!("Windows 服务仅支持 Windows")
            }
        }
    }
}

fn probe_camera(index: u32, grab: Option<PathBuf>) -> Result<()> {
    let cameras = camera::probe_cameras()?;
    if cameras.is_empty() {
        println!("没有找到摄像头");
    } else {
        println!("找到 {} 个摄像头：", cameras.len());
        for camera in cameras {
            println!("  {camera}");
        }
    }
    if let Some(path) = grab {
        let config = config::CameraConfig {
            backend: config::CameraBackend::Msmf,
            index,
            width: 640,
            height: 480,
            fps: 30,
            ..config::CameraConfig::default()
        };
        let mut source = camera::create_camera(&config)?;
        let frame = source.next_frame()?;
        let image = camera::frame_to_rgb_image(&frame)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        image.save(&path)?;
        println!("已保存抓帧: {}", path.display());
    }
    Ok(())
}

fn install_startup(config: PathBuf) -> Result<()> {
    let config = config
        .canonicalize()
        .with_context(|| format!("配置文件不存在: {}", config.display()))?;
    let parsed = config::Config::load(&config)?;
    let exe = std::env::current_exe().context("获取可执行文件路径失败")?;
    let config_text = plain_path(&config);
    let exe_text = plain_path(&exe);
    let run_command = format!("\"{}\" run --config \"{}\"", exe_text, config_text);

    // 通过 wscript 启动一个隐藏窗口的 VBS，避免后台运行时弹出控制台。
    // VBS 使用 UTF-16 LE + BOM 保存，确保中文路径（如 D:\工作区）不被 WSH 按 ANSI 误读。
    let data_dir = parsed.data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let vbs_path = data_dir.join("TvGuard-startup.vbs");
    let vbs = format!(
        "Set sh = CreateObject(\"WScript.Shell\")\r\nsh.Run {}, 0, False\r\n",
        vbs_string_literal(&run_command)
    );
    let mut bytes = vec![0xFF, 0xFE];
    for unit in vbs.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(&vbs_path, bytes)
        .with_context(|| format!("写入启动脚本失败: {}", vbs_path.display()))?;

    let task_command = format!("wscript.exe //B \"{}\"", vbs_path.display());
    let output = Command::new("schtasks")
        .args([
            "/Create",
            "/TN",
            "TvGuard",
            "/SC",
            "ONLOGON",
            "/RL",
            "LIMITED",
            "/TR",
            &task_command,
            "/F",
        ])
        .output()
        .context("调用 schtasks 失败")?;
    if output.status.success() {
        let startup_copy = startup_folder()?.join("TvGuard-startup.vbs");
        let _ = std::fs::remove_file(startup_copy);
        println!("已安装登录启动任务 TvGuard（计划任务）");
        println!("任务命令: {task_command}");
        println!("隐藏启动脚本: {}", vbs_path.display());
        return Ok(());
    }

    // 无管理员权限时 schtasks 可能返回 Access denied；回退到当前用户启动文件夹，无需提权。
    let fallback = startup_folder()?.join("TvGuard-startup.vbs");
    std::fs::copy(&vbs_path, &fallback)
        .with_context(|| format!("写入启动文件夹失败: {}", fallback.display()))?;
    println!("计划任务创建受限，已改为当前用户登录启动（启动文件夹）");
    println!("启动脚本: {}", fallback.display());
    Ok(())
}

fn vbs_string_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn plain_path(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        text
    }
}

fn startup_folder() -> Result<PathBuf> {
    let appdata = std::env::var_os("APPDATA").context("环境变量 APPDATA 未设置")?;
    Ok(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup"))
}

fn uninstall_startup() -> Result<()> {
    let task_output = Command::new("schtasks")
        .args(["/Delete", "/TN", "TvGuard", "/F"])
        .output()
        .context("调用 schtasks 失败")?;
    let task_removed = task_output.status.success();

    let startup_copy = startup_folder()?.join("TvGuard-startup.vbs");
    let folder_removed = startup_copy.exists();
    if folder_removed {
        std::fs::remove_file(&startup_copy)
            .with_context(|| format!("删除启动脚本失败: {}", startup_copy.display()))?;
    }
    if !task_removed && !folder_removed {
        bail!("未找到 TvGuard 登录启动项（任务不存在且启动文件夹无脚本）");
    }
    println!("已删除 TvGuard 登录启动项");
    Ok(())
}

fn install_service(config: PathBuf) -> Result<()> {
    let config = config
        .canonicalize()
        .with_context(|| format!("配置文件不存在: {}", config.display()))?;
    let exe = std::env::current_exe().context("获取可执行文件路径失败")?;
    let bin_path = format!(
        "\"{}\" service --config \"{}\"",
        plain_path(&exe),
        plain_path(&config)
    );
    let status = Command::new("sc.exe")
        .args([
            "create",
            "TvGuard",
            "binPath=",
            &bin_path,
            "start=",
            "auto",
            "DisplayName=",
            "TV Guard 电视护眼守卫",
        ])
        .status()
        .context("调用 sc.exe 失败")?;
    if !status.success() {
        bail!("安装 Windows 服务失败（请以管理员身份运行）");
    }
    println!(
        "已安装服务 TvGuard。请确认 USB 摄像头在服务会话中可访问；否则优先使用 install-startup。"
    );
    Ok(())
}

fn uninstall_service() -> Result<()> {
    let _ = Command::new("sc.exe").args(["stop", "TvGuard"]).status();
    let status = Command::new("sc.exe")
        .args(["delete", "TvGuard"])
        .status()
        .context("调用 sc.exe 失败")?;
    if !status.success() {
        bail!("卸载 Windows 服务失败（请以管理员身份运行）");
    }
    println!("已卸载服务 TvGuard");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vbs_string_escapes_quotes() {
        assert_eq!(vbs_string_literal(r#"say "hi""#), r#""say ""hi""""#);
    }

    #[test]
    fn plain_path_strips_verbatim_prefix() {
        assert_eq!(
            plain_path(std::path::Path::new(r"\\?\C:\work\中文路径\tv-guard")),
            r"C:\work\中文路径\tv-guard"
        );
        assert_eq!(
            plain_path(std::path::Path::new(r"\\?\UNC\server\share\tv-guard")),
            r"\\server\share\tv-guard"
        );
    }
}
