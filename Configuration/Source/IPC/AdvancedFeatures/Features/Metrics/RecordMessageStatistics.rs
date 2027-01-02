//! # LibraryMountain::IPC::AdvancedFeatures::Features::Metrics::RecordMessageStatistics: count one sent or received message and update the running mean processing time

impl AdvancedFeaturesFeatures {
	/// Count one sent or received message and update the running mean
	/// processing time.
	pub async fn RecordMessageStatistics(
		&self,

		sent: bool,

		processing_time_ms: u64,
	) {
		let mut stats = M!(Locked(self.performance_stats));

		if sent {
			stats.total_messages_sent += 1;
		} else {
			stats.total_messages_received += 1;
		}

		let total_messages =
			stats.total_messages_sent + stats.total_messages_received;

		stats.average_processing_time_ms = (stats.average_processing_time_ms
			* (total_messages - 1) as f64
			+ processing_time_ms as f64)
			/ total_messages as f64;
	}
}

use super::*;
