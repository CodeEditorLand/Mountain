impl HealthStatusHealthMonitor {

	/// True when `HealthScore` is at least 70.
	pub fn IsHealthy(&self) -> bool { self.HealthScore >= 70 }
}

use super::*;
