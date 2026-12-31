#[cfg(windows)] // 条件编译属性
use anyhow::Result; // 引入模块 anyhow::Result
#[cfg(windows)] // 条件编译属性
use std::ffi::OsString; // 引入模块 std::ffi::OsString
#[cfg(windows)] // 条件编译属性
use std::future::Future; // 引入模块 std::future::Future
#[cfg(windows)] // 条件编译属性
use std::path::PathBuf; // 引入模块 std::path::PathBuf
#[cfg(windows)] // 条件编译属性
use std::pin::Pin; // 引入模块 std::pin::Pin
#[cfg(windows)] // 条件编译属性
use std::time::Duration; // 引入模块 std::time::Duration

#[cfg(windows)] // 条件编译属性
type ServiceRunner = Box< // 定义类型别名 ServiceRunner
    dyn FnOnce( // 执行语句
            PathBuf, // 构造或分支 PathBuf
            tokio::sync::oneshot::Receiver<()>, // 字段/参数 tokio
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send>> // 赋值 ) -> Pin<Box<dyn Futu...
        + Send, // 执行语句
>; // 执行语句

#[cfg(windows)] // 条件编译属性
static SERVICE_RUNNER: parking_lot::Mutex<Option<ServiceRunner>> = parking_lot::Mutex::new(None); // 定义静态变量 SERVICE_RUNNER

#[cfg(windows)] // 条件编译属性
windows_service::define_windows_service!(ffi_service_main, tv_guard_service_main); // 字段/参数 windows_service

#[cfg(windows)] // 条件编译属性
pub fn run_service<F, Fut>(default_config: PathBuf, runner: F) -> Result<()> // 定义公开函数 run_service
where // 泛型约束条件
    F: FnOnce(PathBuf, tokio::sync::oneshot::Receiver<()>) -> Fut + Send + 'static, // 执行语句
    Fut: Future<Output = Result<()>> + Send + 'static, // 赋值 Fut: Future<Output
{ // 开始代码块
    let _ = default_config; // 绑定变量 _
    *SERVICE_RUNNER.lock() = Some(Box::new(move |cfg, rx| Box::pin(runner(cfg, rx)))); // 赋值 *SERVICE_RUNNER.lock()
    windows_service::service_dispatcher::start("TvGuard", ffi_service_main) // 字段/参数 windows_service
        .map_err(|error| anyhow::anyhow!("启动 Windows 服务失败: {error}"))?; // 错误处理与转换
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn tv_guard_service_main(arguments: Vec<OsString>) { // 定义函数 tv_guard_service_main
    let config_path = parse_config_arg(&arguments).unwrap_or_else(|| PathBuf::from("config.toml")); // 绑定变量 config_path
    if let Err(error) = run_service_impl(config_path) { // 模式匹配条件分支
        tracing::error!("Windows 服务运行失败: {error:#}"); // 记录运行日志
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn parse_config_arg(arguments: &[OsString]) -> Option<PathBuf> { // 定义函数 parse_config_arg
    let mut iter = arguments.iter(); // 声明可变变量 iter
    while let Some(arg) = iter.next() { // 模式匹配循环
        if arg == "--config" { // 条件判断
            return iter.next().map(PathBuf::from); // 返回结果
        } // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn run_service_impl(config_path: PathBuf) -> Result<()> { // 定义函数 run_service_impl
    use windows_service::service::{ // 引入模块 windows_service::service::
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, // 构造或分支 ServiceControl
        ServiceType, // 构造或分支 ServiceType
    }; // 结束代码块
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult}; // 引入模块 windows_service::service_control_hand...

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>(); // 解构绑定变量
    let mut shutdown_tx = Some(shutdown_tx); // 声明可变变量 shutdown_tx
    let event_handler = move |event| -> ServiceControlHandlerResult { // 绑定变量 event_handler
        match event { // 模式匹配分支
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError, // 匹配分支处理
            ServiceControl::Stop => { // 匹配分支处理
                if let Some(tx) = shutdown_tx.take() { // 模式匹配条件分支
                    let _ = tx.send(()); // 绑定变量 _
                } // 结束代码块
                ServiceControlHandlerResult::NoError // 执行语句
            } // 结束代码块
            _ => ServiceControlHandlerResult::NotImplemented, // 匹配分支处理
        } // 结束代码块
    }; // 结束代码块
    let status_handle = service_control_handler::register("TvGuard", event_handler) // 绑定变量 status_handle
        .map_err(|error| anyhow::anyhow!("注册服务控制处理器失败: {error}"))?; // 错误处理与转换
    status_handle // 执行语句
        .set_service_status(ServiceStatus { // 调用方法 set_service_status
            service_type: ServiceType::OWN_PROCESS, // 字段/参数 service_type
            current_state: ServiceState::Running, // 字段/参数 current_state
            controls_accepted: ServiceControlAccept::STOP, // 字段/参数 controls_accepted
            exit_code: ServiceExitCode::Win32(0), // 字段/参数 exit_code
            checkpoint: 0, // 字段/参数 checkpoint
            wait_hint: Duration::default(), // 字段/参数 wait_hint
            process_id: None, // 字段/参数 process_id
        }) // 结束代码块
        .map_err(|error| anyhow::anyhow!("设置服务状态失败: {error}"))?; // 错误处理与转换

    let runtime = tokio::runtime::Builder::new_multi_thread() // 绑定变量 runtime
        .worker_threads(2) // 调用方法 worker_threads
        .enable_all() // 调用方法 enable_all
        .build()?; // 调用方法 build
    let runner = SERVICE_RUNNER // 绑定变量 runner
        .lock() // 调用方法 lock
        .take() // 调用方法 take
        .ok_or_else(|| anyhow::anyhow!("未注册服务入口回调"))?; // 错误处理与转换
    let result = runtime.block_on(runner(config_path, shutdown_rx)); // 绑定变量 result

    let _ = status_handle.set_service_status(ServiceStatus { // 绑定变量 _
        service_type: ServiceType::OWN_PROCESS, // 字段/参数 service_type
        current_state: ServiceState::Stopped, // 字段/参数 current_state
        controls_accepted: ServiceControlAccept::empty(), // 字段/参数 controls_accepted
        exit_code: ServiceExitCode::Win32(if result.is_ok() { 0 } else { 1 }), // 字段/参数 exit_code
        checkpoint: 0, // 字段/参数 checkpoint
        wait_hint: Duration::default(), // 字段/参数 wait_hint
        process_id: None, // 字段/参数 process_id
    }); // 结束代码块
    result // 执行语句
} // 结束代码块
