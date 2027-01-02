//! # LibraryMountain::IPC::Common::ServiceInfo::ServicePerformance::RecordRequest: record one request and fold its response time into the average

impl ServiceInfoServicePerformance {
	/// Record one request and fold its response time into the average.
	pub fn RecordRequest(&mut self, ResponseTimeMs: f64) {
		self.RequestCount += 1;

		if self.AverageResponseTimeMs == 0.0 {
			self.AverageResponseTimeMs = ResponseTimeMs;
		} else {
			self.AverageResponseTimeMs = (self.AverageResponseTimeMs
				* (self.RequestCount - 1) as f64
				+ ResponseTimeMs)
				/ self.RequestCount as f64;
		}

		self.LastUpdated = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
