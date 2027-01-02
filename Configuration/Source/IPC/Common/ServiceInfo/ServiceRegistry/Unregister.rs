//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::Unregister: remove a service by name; stamps `LastDiscovery` only on removal

impl ServiceInfoServiceRegistryRow {
	/// Remove a service by name; stamps `LastDiscovery` only on removal.
	pub fn Unregister(
		&mut self,

		Name: &str,
	) -> Option<ServiceInfo::ServiceInfoServiceInfo> {
		self.Services.remove(Name).map(|Service| {
			self.LastDiscovery = self.Clock.Uptime();

			Service
		})
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
