impl Struct {

	/// Spawn the performance, cache-cleanup and session monitors; returns
	/// `Ok(())` after spawning.
	pub async fn StartMonitoring(&self) -> Result<(), String> {
		dev_log!("lifecycle", "Starting advanced monitoring");

		let features1 = self.CloneFeatures();

		let features2 = self.CloneFeatures();

		let features3 = self.CloneFeatures();

		tokio::spawn(async move {
			features1.MonitorPerformance().await;
		});

		tokio::spawn(async move {
			features2.CleanupCache().await;
		});

		tokio::spawn(async move {
			features3.MonitorCollaborationSessions().await;
		});

		Ok(())
	}
}

use super::*;
