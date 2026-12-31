#[cfg(windows)]
use anyhow::Result;
#[cfg(windows)]
use std::ffi::OsString;
#[cfg(windows)]
use std::future::Future;
#[cfg(windows)]
use std::path::PathBuf;
#[cfg(windows)]
use std::pin::Pin;
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
type ServiceRunner = Box<
    dyn FnOnce(
            PathBuf,
            tokio::sync::oneshot::Receiver<()>,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send>>
        + Send,
>;

#[cfg(windows)]
static SERVICE_RUNNER: parking_lot::Mutex<Option<ServiceRunner>> = parking_lot::Mutex::new(None);

#[cfg(windows)]
windows_service::define_windows_service!(ffi_service_main, tv_guard_service_main);

#[cfg(windows)]
pub fn run_service<F, Fut>(default_config: PathBuf, runner: F) -> Result<()>
where
    F: FnOnce(PathBuf, tokio::sync::oneshot::Receiver<()>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
{
    let _ = default_config;
    *SERVICE_RUNNER.lock() = Some(Box::new(move |cfg, rx| Box::pin(runner(cfg, rx))));
    windows_service::service_dispatcher::start("TvGuard", ffi_service_main)
        .map_err(|error| anyhow::anyhow!("启动 Windows 服务失败: {error}"))?;
    Ok(())
}

#[cfg(windows)]
fn tv_guard_service_main(arguments: Vec<OsString>) {
    let config_path = parse_config_arg(&arguments).unwrap_or_else(|| PathBuf::from("config.toml"));
    if let Err(error) = run_service_impl(config_path) {
        tracing::error!("Windows 服务运行失败: {error:#}");
    }
}

#[cfg(windows)]
fn parse_config_arg(arguments: &[OsString]) -> Option<PathBuf> {
    let mut iter = arguments.iter();
    while let Some(arg) = iter.next() {
        if arg == "--config" {
            return iter.next().map(PathBuf::from);
        }
    }
    None
}

#[cfg(windows)]
fn run_service_impl(config_path: PathBuf) -> Result<()> {
    use windows_service::service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    };
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult};

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let mut shutdown_tx = Some(shutdown_tx);
    let event_handler = move |event| -> ServiceControlHandlerResult {
        match event {
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            ServiceControl::Stop => {
                if let Some(tx) = shutdown_tx.take() {
                    let _ = tx.send(());
                }
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };
    let status_handle = service_control_handler::register("TvGuard", event_handler)
        .map_err(|error| anyhow::anyhow!("注册服务控制处理器失败: {error}"))?;
    status_handle
        .set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: ServiceState::Running,
            controls_accepted: ServiceControlAccept::STOP,
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::default(),
            process_id: None,
        })
        .map_err(|error| anyhow::anyhow!("设置服务状态失败: {error}"))?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let runner = SERVICE_RUNNER
        .lock()
        .take()
        .ok_or_else(|| anyhow::anyhow!("未注册服务入口回调"))?;
    let result = runtime.block_on(runner(config_path, shutdown_rx));

    let _ = status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(if result.is_ok() { 0 } else { 1 }),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    });
    result
}
