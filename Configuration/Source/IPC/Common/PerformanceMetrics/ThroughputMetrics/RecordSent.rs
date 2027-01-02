//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::RecordSent: count one sent message of `Bytes` bytes

impl PerformanceMetricsThroughputMetrics {
	/// Count one sent message of `Bytes` bytes.
	pub fn RecordSent(&mut self, Bytes: u64) {
		self.MessagesSent += 1;

		self.BytesSent += Bytes;
	}
}

use super::*;
