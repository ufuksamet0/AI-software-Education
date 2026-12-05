use std::{io, mem::{size_of, zeroed}};
use windows_sys::Win32::{Foundation::{CloseHandle, HANDLE}, System::JobObjects::{CreateJobObjectW, AssignProcessToJobObject, SetInformationJobObject, JobObjectExtendedLimitInformation, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_ACTIVE_PROCESS}};

pub struct Job(HANDLE);
impl Job {
    /// Caller must supply a valid suspended process handle; resume only after success.
    pub unsafe fn assign_suspended(&self, process: HANDLE) -> io::Result<()> {
        if process.is_null() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "null process handle")); }
        if unsafe { AssignProcessToJobObject(self.0, process) } == 0 { return Err(io::Error::last_os_error()); }
        Ok(())
    }
    pub fn new(memory_bytes: usize, process_limit: u32) -> io::Result<Self> {
        if memory_bytes == 0 || process_limit == 0 { return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid limits")); }
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() { return Err(io::Error::last_os_error()); }
            let job = Self(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            info.BasicLimitInformation.ActiveProcessLimit = process_limit;
            info.JobMemoryLimit = memory_bytes;
            if SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, &info as *const _ as *const _, size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }
    }
}
impl Drop for Job { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_zero_limits() { assert!(Job::new(0, 1).is_err()); }
    #[test] fn creates_limited_job() { assert!(Job::new(64 * 1024 * 1024, 1).is_ok()); }
}
