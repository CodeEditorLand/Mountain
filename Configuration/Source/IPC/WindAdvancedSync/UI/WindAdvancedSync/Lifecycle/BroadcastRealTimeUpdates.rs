impl UIWindAdvancedSync {

	/// Broadcast real-time updates
	pub(in crate::IPC::WindAdvancedSync) async fn BroadcastRealTimeUpdates(
		&self,
	) {
		crate::IPC::WindAdvancedSync::Operations::BroadcastRealTimeUpdates::Fn(
			self,
		)
		.await
	}
}

use super::*;
