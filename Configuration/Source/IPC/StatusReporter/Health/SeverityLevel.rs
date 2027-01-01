//! # LibraryMountain::IPC::StatusReporter::Health::SeverityLevel: issue severity enum
//!
//! ## Contract
//!
//! - Declares `HealthSeverityLevelEnum`: severity rating attached to a
//!   `HealthIssue::HealthHealthIssueRow`: `Low`, `Medium`, `High` or
//!   `Critical`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only enum; nothing reads the level to
//!   change alerting behaviour.

/// Severity rating attached to a health-check finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthSeverityLevelEnum {
	/// Lowest severity rating.
	Low,

	/// Moderate severity rating.
	Medium,

	/// High severity rating.
	High,

	/// Highest severity rating.
	Critical,
}

use serde::{Deserialize, Serialize};
