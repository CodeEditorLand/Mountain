//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::Register: insert or replace a service by name and stamp `LastDiscovery`

impl ServiceInfoServiceRegistryRow {
	/// Insert or replace a service by name and stamp `LastDiscovery`.
	pub fn Register(&mut self, Service: ServiceInfo::ServiceInfoServiceInfo) {
		self.Services.insert(Service.Name.clone(), Service);

		self.LastDiscovery = self.Clock.Uptime();
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
