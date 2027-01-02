//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::StartMonitoring: spawn the performance, cache-cleanup and session monitors; returns `Ok(())` after spawning

impl AdvancedFeaturesFeatures {
	/// Spawn the performance, cache-cleanup and session monitors; returns
	/// `Ok(())` after spawning.
	pub async fn StartMonitoring(&self) -> Result<(), String> {
		dev_log!("lifecycle", "Starting advanced monitoring");

		let features1 = self.CloneFeatures();

		let features2 = self.CloneFeatures();

		let features3 = self.CloneFeatures();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				features1.MonitorPerformance().await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				features2.CleanupCache().await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				features3.MonitorCollaborationSessions().await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		Ok(())
	}
}

use super::*;
