mod attributes;
mod process;
mod app_container;
mod job;
use crate::{RunError, RunEvent, RunSpec, SandboxBackend, validate};

/// Placeholder until OS isolation is implemented and independently tested.
pub struct WindowsSandbox;
impl SandboxBackend for WindowsSandbox {
    fn run(&self, spec: &RunSpec) -> Result<Vec<RunEvent>, RunError> {
        validate(spec)?;
        Err(RunError::IsolationUnavailable)
    }
}
