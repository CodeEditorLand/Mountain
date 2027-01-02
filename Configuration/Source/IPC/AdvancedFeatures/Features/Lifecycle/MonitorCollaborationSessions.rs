//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::MonitorCollaborationSessions: every 30 seconds, starting after the first interval, prune idle sessions through `PublishActiveSessions` and log the active count; an emit

impl AdvancedFeaturesFeatures {
	/// Every 30 seconds, starting after the first interval, prune idle sessions
	/// through `PublishActiveSessions` and log the active count; an emit
	/// failure is logged.
	pub(in crate::IPC::AdvancedFeatures::Model::Features) async fn MonitorCollaborationSessions(
		&self,
	) {
		let mut interval = tokio::time::interval(Duration::from_secs(30));

		// Consume the immediate first tick so the first pass runs after one
		// full interval.
		interval.tick().await;

		loop {
			interval.tick().await;

			match PublishActiveSessions::Fn(
				&self.collaboration_sessions,
				Hosted::Time::Now_Seconds::Fn(),
				|Event, Sessions| {
					M!(self.runtime
						.Environment
						.ApplicationHandle
						.emit(Event, Sessions)
						|> Text)
				},
			) {
				Ok(Count) => {
					dev_log!(
						"lifecycle",
						"Collaboration sessions monitored, {} active",
						Count
					);
				},

				Err(e) => {
					dev_log!(
						"ipc",
						"error: [AdvancedFeatures] Failed to emit \
						 collaboration sessions: {}",
						e
					);
				},
			}
		}
	}
}

use super::*;
