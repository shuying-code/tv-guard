mod app; // 声明子模块 app

use tvg_domain::config; // 引入模块 tvg_domain::config
use tvg_infra_actuators::single_instance; // 引入模块 tvg_infra_actuators::single_instance
use tvg_infra_camera::camera; // 引入模块 tvg_infra_camera::camera

use anyhow::{Context, Result, bail}; // 引入模块 anyhow::
use clap::{Parser, Subcommand}; // 引入模块 clap::
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::process::Command; // 引入模块 std::process::Command

#[derive(Parser)] // 派生常用特征实现
#[command(name = "tv-guard", version, about = "儿童看电视距离守护系统")] // 命令行参数属性
struct Cli { // 定义结构体 Cli
    #[command(subcommand)] // 命令行参数属性
    command: Option<CliCommand>, // 字段/参数 command
} // 结束代码块

#[derive(Subcommand)] // 派生常用特征实现
enum CliCommand { // 定义枚举 CliCommand
    /// 前台运行（调试用）
    Run { // 构造或分支 Run
        #[arg(short, long, default_value = "config.toml")] // 命令行参数属性
        config: PathBuf, // 字段/参数 config
    }, // 结束代码块
    /// 枚举摄像头，可选抓取一帧
    ProbeCamera { // 构造或分支 ProbeCamera
        #[arg(long, default_value_t = 0)] // 命令行参数属性
        index: u32, // 字段/参数 index
        #[arg(long)] // 命令行参数属性
        grab: Option<PathBuf>, // 字段/参数 grab
    }, // 结束代码块
    /// 安装为当前用户登录时隐藏启动（计划任务优先，失败回退启动文件夹）
    InstallStartup { // 构造或分支 InstallStartup
        #[arg(short, long, default_value = "config.toml")] // 命令行参数属性
        config: PathBuf, // 字段/参数 config
    }, // 结束代码块
    /// 删除登录启动计划任务
    UninstallStartup, // 构造或分支 UninstallStartup
    /// 安装为 Windows 服务（需要管理员）
    InstallService { // 构造或分支 InstallService
        #[arg(short, long, default_value = "config.toml")] // 命令行参数属性
        config: PathBuf, // 字段/参数 config
    }, // 结束代码块
    /// 卸载 Windows 服务（需要管理员）
    UninstallService, // 构造或分支 UninstallService
    /// 作为 Windows 服务入口运行（由 SCM 调用）
    Service { // 构造或分支 Service
        #[arg(short, long, default_value = "config.toml")] // 命令行参数属性
        config: PathBuf, // 字段/参数 config
    }, // 结束代码块
} // 结束代码块

#[tokio::main(flavor = "multi_thread", worker_threads = 2)] // 异步运行时主入口
async fn main() -> Result<()> { // 定义异步函数 main
    let cli = Cli::parse(); // 绑定变量 cli
    let needs_single_instance = matches!( // 绑定变量 needs_single_instance
        &cli.command, // 执行语句
        None | Some(CliCommand::Run { .. }) | Some(CliCommand::Service { .. }) // 执行语句
    ); // 执行语句
    let _single_instance = if needs_single_instance { // 绑定变量 _single_instance
        Some(single_instance::SingleInstance::acquire( // 构造有值选项
            r"Global\tv-guard", // 执行语句
        )?) // 执行语句
    } else { // 否则分支
        None // 空选项值
    }; // 结束代码块
    match cli.command.unwrap_or(CliCommand::Run { // 模式匹配分支
        config: PathBuf::from("config.toml"), // 字段/参数 config
    }) { // 执行语句
        CliCommand::Run { config } => app::run(config).await, // 匹配分支处理
        CliCommand::ProbeCamera { index, grab } => probe_camera(index, grab), // 匹配分支处理
        CliCommand::InstallStartup { config } => install_startup(config), // 匹配分支处理
        CliCommand::UninstallStartup => uninstall_startup(), // 匹配分支处理
        CliCommand::InstallService { config } => install_service(config), // 匹配分支处理
        CliCommand::UninstallService => uninstall_service(), // 匹配分支处理
        CliCommand::Service { config } => { // 匹配分支处理
            #[cfg(windows)] // 条件编译属性
            { // 开始代码块
                tvg_infra_actuators::service::run_service(config, |cfg, rx| { // 字段/参数 tvg_infra_actuators
                    app::run_with_shutdown(cfg, Some(rx)) // 字段/参数 app
                }) // 结束代码块
            } // 结束代码块
            #[cfg(not(windows))] // 条件编译属性
            { // 开始代码块
                let _ = config; // 绑定变量 _
                bail!("Windows 服务仅支持 Windows") // 立即返回错误
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn probe_camera(index: u32, grab: Option<PathBuf>) -> Result<()> { // 定义函数 probe_camera
    let cameras = camera::probe_cameras()?; // 绑定变量 cameras
    if cameras.is_empty() { // 条件判断
        println!("没有找到摄像头"); // 输出控制台信息
    } else { // 否则分支
        println!("找到 {} 个摄像头：", cameras.len()); // 输出控制台信息
        for camera in cameras { // 遍历循环
            println!("  {camera}"); // 输出控制台信息
        } // 结束代码块
    } // 结束代码块
    if let Some(path) = grab { // 模式匹配条件分支
        let config = config::CameraConfig { // 绑定变量 config
            backend: config::CameraBackend::Msmf, // 字段/参数 backend
            index, // 传入或列举 index
            width: 640, // 字段/参数 width
            height: 480, // 字段/参数 height
            fps: 30, // 字段/参数 fps
            ..config::CameraConfig::default() // 链式调用
        }; // 结束代码块
        let mut source = camera::create_camera(&config)?; // 声明可变变量 source
        let frame = source.next_frame()?; // 绑定变量 frame
        let image = camera::frame_to_rgb_image(&frame)?; // 绑定变量 image
        if let Some(parent) = path.parent() { // 模式匹配条件分支
            std::fs::create_dir_all(parent)?; // 字段/参数 std
        } // 结束代码块
        image.save(&path)?; // 错误向上传播
        println!("已保存抓帧: {}", path.display()); // 输出控制台信息
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn install_startup(config: PathBuf) -> Result<()> { // 定义函数 install_startup
    let config = config // 绑定变量 config
        .canonicalize() // 调用方法 canonicalize
        .with_context(|| format!("配置文件不存在: {}", config.display()))?; // 错误处理与转换
    let parsed = config::Config::load(&config)?; // 绑定变量 parsed
    let exe = std::env::current_exe().context("获取可执行文件路径失败")?; // 绑定变量 exe
    let config_text = plain_path(&config); // 绑定变量 config_text
    let exe_text = plain_path(&exe); // 绑定变量 exe_text
    let run_command = format!("\"{}\" run --config \"{}\"", exe_text, config_text); // 绑定变量 run_command

    // 通过 wscript 启动一个隐藏窗口的 VBS，避免后台运行时弹出控制台。
    // VBS 使用 UTF-16 LE + BOM 保存，确保中文路径（如 D:\工作区）不被 WSH 按 ANSI 误读。
    let data_dir = parsed.data_dir(); // 绑定变量 data_dir
    std::fs::create_dir_all(&data_dir)?; // 字段/参数 std
    let vbs_path = data_dir.join("TvGuard-startup.vbs"); // 绑定变量 vbs_path
    let vbs = format!( // 绑定变量 vbs
        "Set sh = CreateObject(\"WScript.Shell\")\r\nsh.Run {}, 0, False\r\n", // 赋值 "Set sh
        vbs_string_literal(&run_command) // 调用 vbs_string_literal
    ); // 执行语句
    let mut bytes = vec![0xFF, 0xFE]; // 声明可变变量 bytes
    for unit in vbs.encode_utf16() { // 遍历循环
        bytes.extend_from_slice(&unit.to_le_bytes()); // 执行语句
    } // 结束代码块
    std::fs::write(&vbs_path, bytes) // 字段/参数 std
        .with_context(|| format!("写入启动脚本失败: {}", vbs_path.display()))?; // 错误处理与转换

    let task_command = format!("wscript.exe //B \"{}\"", vbs_path.display()); // 绑定变量 task_command
    let output = Command::new("schtasks") // 绑定变量 output
        .args([ // 调用方法 args
            "/Create", // 执行语句
            "/TN", // 执行语句
            "TvGuard", // 执行语句
            "/SC", // 执行语句
            "ONLOGON", // 执行语句
            "/RL", // 执行语句
            "LIMITED", // 执行语句
            "/TR", // 执行语句
            &task_command, // 执行语句
            "/F", // 执行语句
        ]) // 执行语句
        .output() // 调用方法 output
        .context("调用 schtasks 失败")?; // 错误处理与转换
    if output.status.success() { // 条件判断
        let startup_copy = startup_folder()?.join("TvGuard-startup.vbs"); // 绑定变量 startup_copy
        let _ = std::fs::remove_file(startup_copy); // 绑定变量 _
        println!("已安装登录启动任务 TvGuard（计划任务）"); // 输出控制台信息
        println!("任务命令: {task_command}"); // 输出控制台信息
        println!("隐藏启动脚本: {}", vbs_path.display()); // 输出控制台信息
        return Ok(()); // 返回结果
    } // 结束代码块

    // 无管理员权限时 schtasks 可能返回 Access denied；回退到当前用户启动文件夹，无需提权。
    let fallback = startup_folder()?.join("TvGuard-startup.vbs"); // 绑定变量 fallback
    std::fs::copy(&vbs_path, &fallback) // 字段/参数 std
        .with_context(|| format!("写入启动文件夹失败: {}", fallback.display()))?; // 错误处理与转换
    println!("计划任务创建受限，已改为当前用户登录启动（启动文件夹）"); // 输出控制台信息
    println!("启动脚本: {}", fallback.display()); // 输出控制台信息
    Ok(()) // 返回成功结果
} // 结束代码块

fn vbs_string_literal(value: &str) -> String { // 定义函数 vbs_string_literal
    format!("\"{}\"", value.replace('"', "\"\"")) // 格式化字符串
} // 结束代码块

fn plain_path(path: &std::path::Path) -> String { // 定义函数 plain_path
    let text = path.display().to_string(); // 绑定变量 text
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") { // 模式匹配条件分支
        format!(r"\\{rest}") // 格式化字符串
    } else if let Some(rest) = text.strip_prefix(r"\\?\") { // 否则若满足条件
        rest.to_string() // 执行语句
    } else { // 否则分支
        text // 执行语句
    } // 结束代码块
} // 结束代码块

fn startup_folder() -> Result<PathBuf> { // 定义函数 startup_folder
    let appdata = std::env::var_os("APPDATA").context("环境变量 APPDATA 未设置")?; // 绑定变量 appdata
    Ok(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup")) // 返回成功结果
} // 结束代码块

fn uninstall_startup() -> Result<()> { // 定义函数 uninstall_startup
    let task_output = Command::new("schtasks") // 绑定变量 task_output
        .args(["/Delete", "/TN", "TvGuard", "/F"]) // 调用方法 args
        .output() // 调用方法 output
        .context("调用 schtasks 失败")?; // 错误处理与转换
    let task_removed = task_output.status.success(); // 绑定变量 task_removed

    let startup_copy = startup_folder()?.join("TvGuard-startup.vbs"); // 绑定变量 startup_copy
    let folder_removed = startup_copy.exists(); // 绑定变量 folder_removed
    if folder_removed { // 条件判断
        std::fs::remove_file(&startup_copy) // 字段/参数 std
            .with_context(|| format!("删除启动脚本失败: {}", startup_copy.display()))?; // 错误处理与转换
    } // 结束代码块
    if !task_removed && !folder_removed { // 条件判断
        bail!("未找到 TvGuard 登录启动项（任务不存在且启动文件夹无脚本）"); // 立即返回错误
    } // 结束代码块
    println!("已删除 TvGuard 登录启动项"); // 输出控制台信息
    Ok(()) // 返回成功结果
} // 结束代码块

fn install_service(config: PathBuf) -> Result<()> { // 定义函数 install_service
    let config = config // 绑定变量 config
        .canonicalize() // 调用方法 canonicalize
        .with_context(|| format!("配置文件不存在: {}", config.display()))?; // 错误处理与转换
    let exe = std::env::current_exe().context("获取可执行文件路径失败")?; // 绑定变量 exe
    let bin_path = format!( // 绑定变量 bin_path
        "\"{}\" service --config \"{}\"", // 执行语句
        plain_path(&exe), // 调用 plain_path
        plain_path(&config) // 调用 plain_path
    ); // 执行语句
    let status = Command::new("sc.exe") // 绑定变量 status
        .args([ // 调用方法 args
            "create", // 执行语句
            "TvGuard", // 执行语句
            "binPath=", // 执行语句
            &bin_path, // 执行语句
            "start=", // 执行语句
            "auto", // 执行语句
            "DisplayName=", // 执行语句
            "TV Guard 电视护眼守卫", // 执行语句
        ]) // 执行语句
        .status() // 调用方法 status
        .context("调用 sc.exe 失败")?; // 错误处理与转换
    if !status.success() { // 条件判断
        bail!("安装 Windows 服务失败（请以管理员身份运行）"); // 立即返回错误
    } // 结束代码块
    println!( // 输出控制台信息
        "已安装服务 TvGuard。请确认 USB 摄像头在服务会话中可访问；否则优先使用 install-startup。" // 执行语句
    ); // 执行语句
    Ok(()) // 返回成功结果
} // 结束代码块

fn uninstall_service() -> Result<()> { // 定义函数 uninstall_service
    let _ = Command::new("sc.exe").args(["stop", "TvGuard"]).status(); // 绑定变量 _
    let status = Command::new("sc.exe") // 绑定变量 status
        .args(["delete", "TvGuard"]) // 调用方法 args
        .status() // 调用方法 status
        .context("调用 sc.exe 失败")?; // 错误处理与转换
    if !status.success() { // 条件判断
        bail!("卸载 Windows 服务失败（请以管理员身份运行）"); // 立即返回错误
    } // 结束代码块
    println!("已卸载服务 TvGuard"); // 输出控制台信息
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn vbs_string_escapes_quotes() { // 定义函数 vbs_string_escapes_quotes
        assert_eq!(vbs_string_literal(r#"say "hi""#), r#""say ""hi""""#); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn plain_path_strips_verbatim_prefix() { // 定义函数 plain_path_strips_verbatim_prefix
        assert_eq!( // 断言校验结果
            plain_path(std::path::Path::new(r"\\?\C:\work\中文路径\tv-guard")), // 调用 plain_path
            r"C:\work\中文路径\tv-guard" // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            plain_path(std::path::Path::new(r"\\?\UNC\server\share\tv-guard")), // 调用 plain_path
            r"\\server\share\tv-guard" // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
