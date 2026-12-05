use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WorkspaceKind { Student, Demonstration }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposedPatch { pub relative_path: String, pub base_revision: String, pub replacement: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssistanceLevel { Analysis, Explanation, Hint, Demonstration, ApprovedEdit }
