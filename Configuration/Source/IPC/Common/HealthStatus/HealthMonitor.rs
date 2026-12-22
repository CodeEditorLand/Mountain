//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor: health aggregation
//!
//! ## Contract
//!
//! - `Struct`: aggregate health monitor holding `HealthScore` (0-100), `Issues`
//!   paired with their severity, `RecoveryAttempts` and `LastCheck`.
//! - `AddIssue(&mut Self, HealthIssue::Enum)`: records the issue (duplicates
//!   allowed) and recalculates the score.
//! - `RemoveIssue(&mut Self, &HealthIssue::Enum)`: removes every equal issue
//!   and recalculates; removing an absent issue is a no-op.
//! - `ClearIssues(&mut Self)`: empties the list, resets the score to 100 and
//!   stamps `LastCheck`.
//! - `Recalculate`: starts at 100 and subtracts Low=5, Medium=15, High=25,
//!   Critical=40 per recorded issue, clamped to 0-100.
//! - `IsHealthy() -> bool`: score >= 70; `IsCritical() -> bool`: score < 50.
//! - `IssuesBySeverity(SeverityLevel::Enum) -> Vec<&HealthIssue::Enum>`:
//!   returns the issues at that level in insertion order.
//! - `IncrementRecoveryAttempts(&mut Self)`: increments `RecoveryAttempts`.
//!
//! ## Limits
//!
//! - The score is recomputed from the current issue list only; there is no time
//!   decay or weighting beyond the fixed per-severity penalty.
//! - `LastCheck` is skipped by serde.

use std::time::Instant;

use serde::Serialize;

use crate::IPC::Common::HealthStatus::{HealthIssue, SeverityLevel};

/// Aggregate health state for one component.
#[derive(Debug, Clone, Serialize)]
pub struct Struct {

	/// Current health score, clamped to 0-100.
	pub HealthScore:u8,

	/// Recorded issues paired with the severity they scored at.
	pub Issues:Vec<(HealthIssue::Enum, SeverityLevel::Enum)>,

	/// Number of recovery attempts made so far.
	pub RecoveryAttempts:u32,

	/// Instant of the last score recalculation.
	#[serde(skip)]
	pub LastCheck:Instant,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			HealthScore:100,

			Issues:Vec::new(),

			LastCheck:Instant::now(),

			RecoveryAttempts:0,
		}
	}
}

impl Struct {

	/// Create a monitor at score 100 with no issues.
	pub fn new() -> Self { Self::default() }

	/// Record an issue (duplicates allowed) and recalculate the score.
	pub fn AddIssue(&mut self, Issue:HealthIssue::Enum) {
		let Severity = Issue.Severity();

		self.Issues.push((Issue, Severity));

		self.Recalculate();
	}

	/// Remove every equal issue and recalculate; absent issues are a no-op.
	pub fn RemoveIssue(&mut self, Issue:&HealthIssue::Enum) {
		self.Issues.retain(|(I, _)| I != Issue);

		self.Recalculate();
	}

	/// Empty the issue list, reset the score to 100 and stamp `LastCheck`.
	pub fn ClearIssues(&mut self) {
		self.Issues.clear();

		self.HealthScore = 100;

		self.LastCheck = Instant::now();
	}

	/// Recompute `HealthScore` from the recorded issues and stamp `LastCheck`.
	fn Recalculate(&mut self) {
		let mut Score:i32 = 100;

		for (_, Severity) in &self.Issues {
			Score -= match Severity {
				SeverityLevel::Enum::Low => 5,

				SeverityLevel::Enum::Medium => 15,

				SeverityLevel::Enum::High => 25,

				SeverityLevel::Enum::Critical => 40,
			};
		}

		self.HealthScore = Score.max(0).min(100) as u8;

		self.LastCheck = Instant::now();
	}

	/// True when `HealthScore` is at least 70.
	pub fn IsHealthy(&self) -> bool { self.HealthScore >= 70 }

	/// True when `HealthScore` is below 50.
	pub fn IsCritical(&self) -> bool { self.HealthScore < 50 }

	/// Return the recorded issues whose severity equals `Severity`, in
	/// insertion order.
	pub fn IssuesBySeverity(
		&self,

		Severity:SeverityLevel::Enum,
	) -> Vec<&HealthIssue::Enum> {
		self.Issues
			.iter()
			.filter(|(_, S)| *S == Severity)
			.map(|(I, _)| I)
			.collect()
	}

	/// Increment `RecoveryAttempts` by one.
	pub fn IncrementRecoveryAttempts(&mut self) { self.RecoveryAttempts += 1; }
}
