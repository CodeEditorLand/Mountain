//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor: health aggregation
//!
//! ## Contract
//!
//! - `HealthStatusHealthMonitor`: aggregate health monitor holding
//!   `HealthScore` (0-100), `Issues` paired with their severity,
//!   `RecoveryAttempts` and `LastCheck`.
//! - `AddIssue(&mut Self, HealthIssue::HealthStatusHealthIssue)`: records the
//!   issue (duplicates allowed) and recalculates the score.
//! - `RemoveIssue(&mut Self, &HealthIssue::HealthStatusHealthIssue)`: removes
//!   every equal issue and recalculates; removing an absent issue is a no-op.
//! - `ClearIssues(&mut Self)`: empties the list, resets the score to 100 and
//!   stamps `LastCheck`.
//! - `Recalculate`: starts at 100 and subtracts Low=5, Medium=15, High=25,
//!   Critical=40 per recorded issue, clamped to 0-100.
//! - `IsHealthy() -> bool`: score >= 70; `IsCritical() -> bool`: score < 50.
//! - `IssuesBySeverity(SeverityLevel::HealthStatusSeverityLevelEnumType) ->
//!   Vec<&HealthIssue::HealthStatusHealthIssue>`: returns the issues at that
//!   level in insertion order.
//! - `IncrementRecoveryAttempts(&mut Self)`: increments `RecoveryAttempts`.
//!
//! ## Limits
//!
//! - The score is recomputed from the current issue list only; there is no time
//!   decay or weighting beyond the fixed per-severity penalty.
//! - `LastCheck` is skipped by serde.

pub mod New;

pub mod AddIssue;

pub mod RemoveIssue;

pub mod ClearIssues;

pub mod Recalculate;

pub mod IsHealthy;

pub mod IsCritical;

pub mod IssuesBySeverity;

pub mod IncrementRecoveryAttempts;

pub mod ImplDefault;

/// Aggregate health state for one component.
#[derive(Debug, Clone, Serialize)]
pub struct HealthStatusHealthMonitor {
	/// Current health score, clamped to 0-100.
	pub HealthScore: u8,

	/// Recorded issues paired with the severity they scored at.
	pub Issues: Vec<(
		HealthIssue::HealthStatusHealthIssue,
		SeverityLevel::HealthStatusSeverityLevelEnumType,
	)>,

	/// Number of recovery attempts made so far.
	pub RecoveryAttempts: u32,

	/// Wall-clock epoch milliseconds of the last score recalculation.
	#[serde(skip)]
	pub LastCheck: u64,
}

use serde::Serialize;

use crate::IPC::Common::HealthStatus::{HealthIssue, SeverityLevel};
