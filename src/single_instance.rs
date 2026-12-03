use anyhow::Result;

#[cfg(windows)]
pub struct SingleInstance {
    handle: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
unsafe impl Send for SingleInstance {}

#[cfg(windows)]
impl SingleInstance {
    pub fn acquire(name: &str) -> Result<Self> {
        use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
        use windows_sys::Win32::System::Threading::CreateMutexW;

        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        if handle.is_null() {
            let code = unsafe { GetLastError() };
            return Err(std::io::Error::from_raw_os_error(code as i32))
                .map_err(|error| anyhow::anyhow!("创建单实例互斥锁失败: {error}"));
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            anyhow::bail!("已有 TV Guard 实例正在运行，拒绝重复启动");
        }
        Ok(Self { handle })
    }
}

#[cfg(windows)]
impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.handle) };
    }
}

#[cfg(not(windows))]
pub struct SingleInstance;

#[cfg(not(windows))]
impl SingleInstance {
    pub fn acquire(_name: &str) -> Result<Self> {
        Ok(Self)
    }
}

#[cfg(all(windows, test))]
mod tests {
    use super::*;

    #[test]
    fn second_instance_is_rejected() {
        let name = format!(r"Local\tv-guard-test-{}", std::process::id());
        let first = SingleInstance::acquire(&name).unwrap();
        assert!(SingleInstance::acquire(&name).is_err());
        drop(first);
        assert!(SingleInstance::acquire(&name).is_ok());
    }
}
