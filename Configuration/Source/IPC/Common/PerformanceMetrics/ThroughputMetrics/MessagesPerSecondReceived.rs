//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::MessagesPerSecondReceived: received messages per second since `StartTime`, or `0.0` when no time has elapsed

impl PerformanceMetricsThroughputMetrics {
	/// Received messages per second since `StartTime`, or `0.0` when no time
	/// has elapsed.
	pub fn MessagesPerSecondReceived(&self) -> f64 {
		let Elapsed =
			self.Clock.Uptime().saturating_sub(self.StartTime).as_secs_f64();

		if Elapsed > 0.0 { self.MessagesReceived as f64 / Elapsed } else { 0.0 }
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
