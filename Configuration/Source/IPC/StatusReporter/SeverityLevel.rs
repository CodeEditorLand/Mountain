//! # Mountain::IPC::StatusReporter::SeverityLevel: issue severity enum
//!
//! ## What this is
//!
//! Severity rating attached to a `HealthIssue::Struct`: `Low`, `Medium`,
//! `High` or `Critical`; drives whether an alert is informational or pages
//! on-call.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	Low,

	Medium,

	High,

	Critical,
}
