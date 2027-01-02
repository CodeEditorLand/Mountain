//! # LibraryMountain::IPC::Common::HealthStatus::HealthMonitor::IsHealthy: true when `HealthScore` is at least 70

impl HealthStatusHealthMonitor {
	/// True when `HealthScore` is at least 70.
	pub fn IsHealthy(&self) -> bool { self.HealthScore >= 70 }
}

use super::*;
