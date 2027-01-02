//! # LibraryMountain::IPC::AdvancedFeatures::Features::Metrics::RecordError: increment the cumulative error count

impl AdvancedFeaturesFeatures {
	/// Increment the cumulative error count.
	pub async fn RecordError(&self) {
		let mut stats = M!(Locked(self.performance_stats));

		stats.error_count += 1;
	}
}

use super::*;
