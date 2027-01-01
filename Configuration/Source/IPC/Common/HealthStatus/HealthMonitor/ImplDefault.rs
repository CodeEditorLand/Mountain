impl Default for HealthStatusHealthMonitor {
	fn default() -> Self {
		Self {
			HealthScore: 100,

			Issues: Vec::new(),

			LastCheck: Hosted::Time::Now_Millis::Fn(),

			RecoveryAttempts: 0,
		}
	}
}

use super::*;
