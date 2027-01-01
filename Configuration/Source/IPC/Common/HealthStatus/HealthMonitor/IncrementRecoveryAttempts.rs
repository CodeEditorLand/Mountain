impl HealthStatusHealthMonitor {

	/// Increment `RecoveryAttempts` by one.
	pub fn IncrementRecoveryAttempts(&mut self) { self.RecoveryAttempts += 1; }
}

use super::*;
