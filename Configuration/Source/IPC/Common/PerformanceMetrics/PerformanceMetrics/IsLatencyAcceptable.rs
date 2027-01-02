//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::IsLatencyAcceptable: true when average latency is at most `ThresholdMs` and peak latency is at most twice `ThresholdMs`

impl PerformanceMetricsPerformanceMetrics {
	/// True when average latency is at most `ThresholdMs` and peak latency is
	/// at most twice `ThresholdMs`.
	pub fn IsLatencyAcceptable(&self, ThresholdMs: f64) -> bool {
		self.AverageLatencyMs <= ThresholdMs
			&& self.PeakLatencyMs <= ThresholdMs * 2.0
	}
}

use super::*;
