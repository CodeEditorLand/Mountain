//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::MonitorPerformance: emit `ipc-performance-stats` every 10 seconds, starting after the first interval so boot does not run a monitoring pass before the window

impl AdvancedFeaturesFeatures {
	/// Emit `ipc-performance-stats` every 10 seconds, starting after the first
	/// interval so boot does not run a monitoring pass before the window
	/// subscribes; an emit failure is logged and the loop continues.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn MonitorPerformance(
		&self,
	) {
		let mut interval = tokio::time::interval(Duration::from_secs(10));

		// Consume the immediate first tick so the first pass runs after one
		// full interval.
		interval.tick().await;

		loop {
			interval.tick().await;

			let stats = self.CalculatePerformanceStats().await;

			match self
				.runtime
				.Environment
				.ApplicationHandle
				.emit("ipc-performance-stats", &stats)
			{
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [AdvancedFeatures] Failed to emit performance \
						 stats: {}",
						e
					);
				},

				Ok(_) => {},
			}

			dev_log!("lifecycle", "Performance stats updated");
		}
	}
}

use super::*;
