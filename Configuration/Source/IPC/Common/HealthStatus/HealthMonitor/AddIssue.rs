//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::AddIssue: record an issue (duplicates allowed) and recalculate the score

impl HealthStatusHealthMonitor {
	/// Record an issue (duplicates allowed) and recalculate the score.
	pub fn AddIssue(&mut self, Issue: HealthIssue::HealthStatusHealthIssue) {
		let Severity = Issue.Severity();

		self.Issues.push((Issue, Severity));

		self.Recalculate();
	}
}

use super::*;
