//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::SuccessRate: success fraction; `1.0` when `TotalMessages` is zero

impl PerformanceMetricsPerformanceMetrics {
	/// Success fraction; `1.0` when `TotalMessages` is zero.
	pub fn SuccessRate(&self) -> f64 {
		if self.TotalMessages == 0 {
			return 1.0;
		}

		1.0 - (self.FailedMessages as f64 / self.TotalMessages as f64)
	}
}

use super::*;
