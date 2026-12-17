//! # Mountain::IPC::StatusReporter::HealthIssue
//!
//! ## What this is
//!
//! Single health-check finding: issue type, severity, description, detection
//! time and optional resolution time; carried in
//! `HealthMonitor::Struct::issues_detected`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::{HealthIssueType, SeverityLevel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub issue_type:HealthIssueType::Enum,

	pub severity:SeverityLevel::Enum,

	pub description:String,

	pub detected_at:u64,

	pub resolved_at:Option<u64>,
}
