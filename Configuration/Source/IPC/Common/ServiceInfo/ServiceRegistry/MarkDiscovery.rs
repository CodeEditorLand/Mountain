//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::MarkDiscovery: reset `LastDiscovery` to now

impl ServiceInfoServiceRegistryRow {
	/// Reset `LastDiscovery` to now.
	pub fn MarkDiscovery(&mut self) {
		self.LastDiscovery = self.Clock.Uptime();
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
