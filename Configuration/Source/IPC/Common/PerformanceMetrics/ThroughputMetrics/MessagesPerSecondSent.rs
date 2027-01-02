//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::MessagesPerSecondSent: sent messages per second since `StartTime`, or `0.0` when no time has elapsed

impl PerformanceMetricsThroughputMetrics {
	/// Sent messages per second since `StartTime`, or `0.0` when no time has
	/// elapsed.
	pub fn MessagesPerSecondSent(&self) -> f64 {
		let Elapsed =
			self.Clock.Uptime().saturating_sub(self.StartTime).as_secs_f64();

		if Elapsed > 0.0 { self.MessagesSent as f64 / Elapsed } else { 0.0 }
	}
}

use Hosted::Time::Clock::Clock as _;

use super::*;
