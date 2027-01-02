//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::HealthyServices: all registered services whose `IsHealthy` returns `true`

impl ServiceInfoServiceRegistryRow {
	/// All registered services whose `IsHealthy` returns `true`.
	pub fn HealthyServices(&self) -> Vec<&ServiceInfo::ServiceInfoServiceInfo> {
		self.Services.values().filter(|S| S.IsHealthy()).collect()
	}
}

use super::*;
