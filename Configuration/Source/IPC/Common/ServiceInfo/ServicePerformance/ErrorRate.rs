//! # LibraryMountain::IPC::Common::ServiceInfo::ServicePerformance::ErrorRate: error-to-request ratio, or `0.0` when no request was recorded

impl ServiceInfoServicePerformance {
	/// Error-to-request ratio, or `0.0` when no request was recorded.
	pub fn ErrorRate(&self) -> f64 {
		if self.RequestCount == 0 {
			return 0.0;
		}

		self.ErrorCount as f64 / self.RequestCount as f64
	}
}

use super::*;
