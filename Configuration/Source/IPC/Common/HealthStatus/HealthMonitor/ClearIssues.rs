//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::ClearIssues: empty the issue list, reset the score to 100 and stamp `LastCheck`

impl HealthStatusHealthMonitor {
	/// Empty the issue list, reset the score to 100 and stamp `LastCheck`.
	pub fn ClearIssues(&mut self) {
		self.Issues.clear();

		self.HealthScore = 100;

		self.LastCheck = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
