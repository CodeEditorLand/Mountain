//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::IsCritical: true when `HealthScore` is below 50

impl HealthStatusHealthMonitor {
	/// True when `HealthScore` is below 50.
	pub fn IsCritical(&self) -> bool { self.HealthScore < 50 }
}

use super::*;
