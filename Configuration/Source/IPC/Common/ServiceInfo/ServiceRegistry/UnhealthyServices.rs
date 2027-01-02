//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::UnhealthyServices: all registered services whose `IsHealthy` returns `false`

impl ServiceInfoServiceRegistryRow {
	/// All registered services whose `IsHealthy` returns `false`.
	pub fn UnhealthyServices(
		&self,
	) -> Vec<&ServiceInfo::ServiceInfoServiceInfo> {
		self.Services.values().filter(|S| !S.IsHealthy()).collect()
	}
}

use super::*;
