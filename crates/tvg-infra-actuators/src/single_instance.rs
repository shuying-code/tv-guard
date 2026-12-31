use anyhow::Result; // 引入模块 anyhow::Result

#[cfg(windows)] // 条件编译属性
pub struct SingleInstance { // 定义结构体 SingleInstance
    handle: windows_sys::Win32::Foundation::HANDLE, // 字段/参数 handle
} // 结束代码块

#[cfg(windows)] // 条件编译属性
unsafe impl Send for SingleInstance {} // 实现方法或特征

#[cfg(windows)] // 条件编译属性
impl SingleInstance { // 实现方法或特征
    pub fn acquire(name: &str) -> Result<Self> { // 定义公开函数 acquire
        use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError}; // 引入模块 windows_sys::Win32::Foundation::
        use windows_sys::Win32::System::Threading::CreateMutexW; // 引入模块 windows_sys::Win32::System::Threading...

        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect(); // 绑定变量 wide
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) }; // 绑定变量 handle
        if handle.is_null() { // 条件判断
            let code = unsafe { GetLastError() }; // 绑定变量 code
            return Err(std::io::Error::from_raw_os_error(code as i32)) // 返回结果
                .map_err(|error| anyhow::anyhow!("创建单实例互斥锁失败: {error}")); // 错误处理与转换
        } // 结束代码块
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS { // 条件判断
            unsafe { CloseHandle(handle) }; // 不安全代码块
            anyhow::bail!("已有 TV Guard 实例正在运行，拒绝重复启动"); // 立即返回错误
        } // 结束代码块
        Ok(Self { handle }) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
impl Drop for SingleInstance { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.handle) }; // 不安全代码块
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub struct SingleInstance; // 定义结构体 SingleInstance

#[cfg(not(windows))] // 条件编译属性
impl SingleInstance { // 实现方法或特征
    pub fn acquire(_name: &str) -> Result<Self> { // 定义公开函数 acquire
        Ok(Self) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[cfg(all(windows, test))] // 条件编译属性
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn second_instance_is_rejected() { // 定义函数 second_instance_is_rejected
        let name = format!(r"Local\tv-guard-test-{}", std::process::id()); // 绑定变量 name
        let first = SingleInstance::acquire(&name).unwrap(); // 绑定变量 first
        assert!(SingleInstance::acquire(&name).is_err()); // 断言校验结果
        drop(first); // 调用 drop
        assert!(SingleInstance::acquire(&name).is_ok()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
