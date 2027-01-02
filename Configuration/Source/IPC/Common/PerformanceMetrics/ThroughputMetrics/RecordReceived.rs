//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::RecordReceived: count one received message of `Bytes` bytes

impl PerformanceMetricsThroughputMetrics {
	/// Count one received message of `Bytes` bytes.
	pub fn RecordReceived(&mut self, Bytes: u64) {
		self.MessagesReceived += 1;

		self.BytesReceived += Bytes;
	}
}

use super::*;
