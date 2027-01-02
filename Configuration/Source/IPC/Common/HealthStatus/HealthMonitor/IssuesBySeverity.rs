//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::IssuesBySeverity: return the recorded issues whose severity equals `Severity`, in insertion order

impl HealthStatusHealthMonitor {
	/// Return the recorded issues whose severity equals `Severity`, in
	/// insertion order.
	pub fn IssuesBySeverity(
		&self,

		Severity: SeverityLevel::HealthStatusSeverityLevelEnumType,
	) -> Vec<&HealthIssue::HealthStatusHealthIssue> {
		self.Issues
			.iter()
			.filter(|(_, S)| *S == Severity)
			.map(|(I, _)| I)
			.collect()
	}
}

use super::*;
