//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::RecordMessage: fold one latency sample into the running mean and peak, increment `TotalMessages` and stamp `LastUpdated`

impl PerformanceMetricsPerformanceMetrics {
	/// Fold one latency sample into the running mean and peak, increment
	/// `TotalMessages` and stamp `LastUpdated`.
	pub fn RecordMessage(&mut self, Latency: Duration) {
		let LatencyMs = Latency.as_millis() as f64;

		if self.TotalMessages > 0 {
			self.AverageLatencyMs =
				(self.AverageLatencyMs * self.TotalMessages as f64 + LatencyMs)
					/ (self.TotalMessages + 1) as f64;
		} else {
			self.AverageLatencyMs = LatencyMs;
		}

		if LatencyMs > self.PeakLatencyMs {
			self.PeakLatencyMs = LatencyMs;
		}

		self.TotalMessages += 1;

		self.LastUpdated = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
