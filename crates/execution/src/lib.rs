//! Execution contracts. No native process execution is enabled.
use std::path::PathBuf;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceLimits { pub timeout_ms: u64, pub memory_bytes: u64, pub output_bytes: usize }
#[derive(Debug, Clone)]
pub struct RunSpec { pub workspace: PathBuf, pub source: PathBuf, pub limits: ResourceLimits }
#[derive(Debug, PartialEq, Eq)]
pub enum RunError { IsolationUnavailable, InvalidLimits, InvalidPath }
#[derive(Debug, PartialEq, Eq)]
pub enum RunEvent { Stdout(Vec<u8>), Stderr(Vec<u8>), Exited(i32), TimedOut }
pub trait SandboxBackend {
    fn run(&self, spec: &RunSpec) -> Result<Vec<RunEvent>, RunError>;
}
pub struct DisabledSandbox;
impl SandboxBackend for DisabledSandbox {
    fn run(&self, _: &RunSpec) -> Result<Vec<RunEvent>, RunError> {
        Err(RunError::IsolationUnavailable)
    }
}
pub fn validate(spec: &RunSpec) -> Result<(), RunError> {
    if spec.limits.timeout_ms == 0 || spec.limits.memory_bytes == 0 || spec.limits.output_bytes == 0 { return Err(RunError::InvalidLimits); }
    if !spec.workspace.is_absolute() || spec.source.as_os_str().is_empty() || spec.source.components().any(|c| !matches!(c, std::path::Component::Normal(_))) { return Err(RunError::InvalidPath); }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_backend_never_executes() {
        let spec = RunSpec { workspace: PathBuf::new(), source: "main.py".into(), limits: ResourceLimits { timeout_ms: 1000, memory_bytes: 1024, output_bytes: 1024 } };
        assert_eq!(DisabledSandbox.run(&spec), Err(RunError::IsolationUnavailable));
    }
    #[test] fn rejects_parent_traversal() {
        let spec = RunSpec { workspace: std::env::temp_dir(), source: "../main.py".into(), limits: ResourceLimits { timeout_ms: 1000, memory_bytes: 1024, output_bytes: 1024 } };
        assert_eq!(validate(&spec), Err(RunError::InvalidPath));
    }
}

#[cfg(target_os = "windows")]
pub mod windows;
