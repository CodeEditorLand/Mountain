//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::RecordFailure: increment `FailedMessages` and stamp `LastUpdated`

impl PerformanceMetricsPerformanceMetrics {
	/// Increment `FailedMessages` and stamp `LastUpdated`.
	pub fn RecordFailure(&mut self) {
		self.FailedMessages += 1;

		self.LastUpdated = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
