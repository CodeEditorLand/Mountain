//! # LibraryMountain::IPC::Common::ServiceInfo::ServicePerformance::RecordError: record one error and stamp `LastUpdated`

impl ServiceInfoServicePerformance {
	/// Record one error and stamp `LastUpdated`.
	pub fn RecordError(&mut self) {
		self.ErrorCount += 1;

		self.LastUpdated = Hosted::Time::Now_Millis::Fn();
	}
}

use super::*;
