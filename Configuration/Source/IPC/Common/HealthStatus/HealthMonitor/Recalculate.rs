impl Struct {
	/// Recompute `HealthScore` from the recorded issues and stamp `LastCheck`.
	pub(in crate::IPC::Common::HealthStatus::HealthMonitor) fn Recalculate(
		&mut self,
	) {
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

		self.LastCheck = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
