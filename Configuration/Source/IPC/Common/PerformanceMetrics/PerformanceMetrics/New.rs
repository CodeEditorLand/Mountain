//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::New: create a snapshot with zero counters, zero latencies and compression ratio `1.0`

impl PerformanceMetricsPerformanceMetrics {
	/// Create a snapshot with zero counters, zero latencies and compression
	/// ratio `1.0`.
	pub fn new() -> Self {
		Self {
			AverageLatencyMs: 0.0,

			CPUUsagePercent: 0.0,

			CompressionRatio: 1.0,

			FailedMessages: 0,

			LastUpdated: Hosted::Time::Now_Millis::Fn(),

			MemoryUsageBytes: 0,

			MessagesPerSecond: 0.0,

			PeakLatencyMs: 0.0,

			PoolUtilization: 0.0,

			TotalMessages: 0,
		}
	}
}

use super::*;
