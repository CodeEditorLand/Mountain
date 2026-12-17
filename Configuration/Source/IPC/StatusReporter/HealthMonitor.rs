//! # Mountain::IPC::StatusReporter::HealthMonitor
//!
//! ## What this is
//!
//! Aggregated health snapshot: 0–100 score, the `HealthIssue::Struct` entries
//! that drove deductions, last-check timestamp and automatic-recovery attempt
//! counter.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::HealthIssue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub health_score:f64,

	pub last_health_check:u64,

	pub issues_detected:Vec<HealthIssue::Struct>,

	pub recovery_attempts:u32,
}
