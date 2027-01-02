//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::RemoveIssue: remove every equal issue and recalculate; absent issues are a no-op

impl HealthStatusHealthMonitor {
	/// Remove every equal issue and recalculate; absent issues are a no-op.
	pub fn RemoveIssue(
		&mut self,

		Issue: &HealthIssue::HealthStatusHealthIssue,
	) {
		self.Issues.retain(|(I, _)| I != Issue);

		self.Recalculate();
	}
}

use super::*;
