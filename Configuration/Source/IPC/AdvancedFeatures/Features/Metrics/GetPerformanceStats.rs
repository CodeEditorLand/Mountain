//! # LibraryMountain::IPC::AdvancedFeatures::Features::Metrics::GetPerformanceStats: return a refreshed clone of the performance stats

impl AdvancedFeaturesFeatures {
	/// Return a refreshed clone of the performance stats.
	pub async fn GetPerformanceStats(
		&self,
	) -> Result<PerformanceStats, String> {
		Ok(self.CalculatePerformanceStats().await)
	}
}

use super::*;
