use std::io;
use windows_sys::Win32::{Foundation::{CloseHandle,HANDLE},System::Threading::{TerminateProcess,ResumeThread,PROCESS_INFORMATION}};
use super::job::Job;

/// Owns handles returned by a successful suspended process creation.
/// Until the full isolation backend is verified, no production caller is enabled.
pub(super) struct SuspendedProcess {
    process: HANDLE,
    thread: HANDLE,
}
impl SuspendedProcess {
    /// Safety: info must contain exclusively owned, valid handles to a suspended process.
    pub(super) unsafe fn from_created(info: PROCESS_INFORMATION) -> Self {
        Self { process: info.hProcess, thread: info.hThread }
    }
    /// Safety: caller must have established AppContainer and filesystem policy.
    pub(super) unsafe fn resume_after_assignment(&self, job: &Job) -> io::Result<()> {
        unsafe { job.assign_suspended(self.process)?; }
        if unsafe { ResumeThread(self.thread) } != 1 {
            return Err(io::Error::other("unexpected resume result"));
        }
        Ok(())
    }
}
impl Drop for SuspendedProcess {
    fn drop(&mut self) {
        unsafe {
            TerminateProcess(self.process, 1);
            CloseHandle(self.thread);
            CloseHandle(self.process);
        }
    }
}
