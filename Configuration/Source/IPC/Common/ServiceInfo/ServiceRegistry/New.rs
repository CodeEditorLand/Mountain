//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::New: build an empty registry with the given discovery interval

impl ServiceInfoServiceRegistryRow {
	/// Build an empty registry with the given discovery interval.
	pub fn new(DiscoveryInterval: Duration) -> Self {
		Self::With_Clock(
			DiscoveryInterval,
			Arc::new(Hosted::Time::System_Clock::System_Clock::New()),
		)
	}

	/// Build an empty registry over an injected monotonic clock.
	pub fn With_Clock(
		DiscoveryInterval: Duration,

		Clock: Arc<dyn Hosted::Time::Clock::Clock>,
	) -> Self {
		let Now = Clock.Uptime();

		Self {
			Clock,

			DiscoveryInterval,

			LastDiscovery: Now,

			Services: BBTreeMap::new(),
		}
	}
}

use Hosted::Time::Clock::Clock as _;
use bbtree::unsync::BBTreeMap;

use super::*;
