impl Struct {

	/// Set `connection_uptime` to the seconds since `last_update`, stamp
	/// `last_update` with now and return a clone of the stats.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn CalculatePerformanceStats(
		&self,
	) -> PerformanceStats {
		let mut stats = M!(Locked(self.performance_stats));

		stats.connection_uptime =
			M!(Since(SystemTime::now())) - stats.last_update;

		stats.last_update = M!(Since(SystemTime::now()));

		stats.clone()
	}
}

use super::*;
