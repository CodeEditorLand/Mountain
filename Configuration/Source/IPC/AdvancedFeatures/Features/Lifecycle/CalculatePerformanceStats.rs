//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::CalculatePerformanceStats: set `connection_uptime` to the seconds since `last_update`, stamp `last_update` with now and return a clone of the stats

impl AdvancedFeaturesFeatures {
	/// Set `connection_uptime` to the seconds since `last_update`, stamp
	/// `last_update` with now and return a clone of the stats.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn CalculatePerformanceStats(
		&self,
	) -> PerformanceStats {
		let mut stats = M!(Locked(self.performance_stats));

		stats.connection_uptime =
			Hosted::Time::Now_Seconds::Fn() - stats.last_update;

		stats.last_update = Hosted::Time::Now_Seconds::Fn();

		stats.clone()
	}
}

use super::*;
