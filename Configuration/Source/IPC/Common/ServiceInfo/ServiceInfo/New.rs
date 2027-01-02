//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::New: build a service in `Starting` state with empty counters and no endpoint

impl ServiceInfoServiceInfo {
	/// Build a service in `Starting` state with empty counters and no endpoint.
	pub fn new(Name: impl Into<String>, Version: impl Into<String>) -> Self {
		Self::With_Clock(
			Name,
			Version,
			Arc::new(Hosted::Time::System_Clock::System_Clock::New()),
		)
	}

	/// Build a service in `Starting` state over an injected monotonic clock.
	pub fn With_Clock(
		Name: impl Into<String>,

		Version: impl Into<String>,

		Clock: Arc<dyn Hosted::Time::Clock::Clock>,
	) -> Self {
		let Now = Clock.Uptime();

		Self {
			Dependencies: Vec::new(),

			Endpoint: None,

			Clock,

			LastHeartbeat: None,

			Name: Name.into(),

			Performance: ServicePerformance::ServiceInfoServicePerformance::new(
			),

			State: ServiceState::ServiceInfoServiceStateEnum::Starting,

			StateSince: Now,

			Uptime: Duration::ZERO,

			Version: Version.into(),
		}
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
