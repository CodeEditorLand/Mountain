//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::New: create zeroed counters with `StartTime` set to now

impl PerformanceMetricsThroughputMetrics {
	/// Create zeroed counters with `StartTime` set to now.
	pub fn new() -> Self {
		Self::With_Clock(Arc::new(Hosted::Time::System_Clock::System_Clock::New()))
	}

	/// Create zeroed counters over an injected monotonic clock.
	pub fn With_Clock(Clock: Arc<dyn Hosted::Time::Clock::Clock>) -> Self {
		let Now = Clock.Uptime();

		Self {
			BytesReceived: 0,

			BytesSent: 0,

			Clock,

			MessagesReceived: 0,

			MessagesSent: 0,

			StartTime: Now,
		}
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
