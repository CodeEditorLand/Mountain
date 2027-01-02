//! # LibraryMountain::IPC::Common::ServiceInfo::ServicePerformance::New: build a zeroed performance snapshot

impl ServiceInfoServicePerformance {
	/// Build a zeroed performance snapshot.
	pub fn new() -> Self {
		Self {
			AverageResponseTimeMs: 0.0,

			ErrorCount: 0,

			LastUpdated: Hosted::Time::Now_Millis::Fn(),

			RequestCount: 0,
		}
	}
}

use super::*;
