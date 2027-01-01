impl HealthStatusHealthMonitor {

	/// True when `HealthScore` is below 50.
	pub fn IsCritical(&self) -> bool { self.HealthScore < 50 }
}

use super::*;
