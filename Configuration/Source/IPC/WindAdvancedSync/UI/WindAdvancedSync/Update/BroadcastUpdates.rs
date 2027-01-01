impl UIWindAdvancedSync {
	/// Broadcast updates to subscribers
	pub(in crate::IPC::WindAdvancedSync) async fn BroadcastUpdates(
		&self,

		updates: Vec<RealTimeUpdate>,
	) -> Result<(), String> {
		crate::IPC::WindAdvancedSync::Operations::BroadcastUpdates::Fn(
			self, updates,
		)
		.await
	}
}

use super::*;
