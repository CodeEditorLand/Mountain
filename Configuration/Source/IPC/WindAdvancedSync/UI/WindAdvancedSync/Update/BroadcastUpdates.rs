//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Update::BroadcastUpdates: broadcast updates to subscribers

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
