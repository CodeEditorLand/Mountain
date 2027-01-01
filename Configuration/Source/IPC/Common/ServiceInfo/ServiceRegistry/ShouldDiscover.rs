impl ServiceInfoServiceRegistryRow {

	/// Whether `DiscoveryInterval` has elapsed since `LastDiscovery`.
	pub fn ShouldDiscover(&self) -> bool {
		self.Clock.Uptime().saturating_sub(self.LastDiscovery)

			>= self.DiscoveryInterval
	}
}

use Hosted::Time::Clock as _;

use super::*;
