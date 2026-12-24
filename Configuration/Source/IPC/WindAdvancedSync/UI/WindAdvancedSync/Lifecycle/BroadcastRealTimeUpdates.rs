use super::*;

impl Struct {

	/// Broadcast real-time updates
	pub(in crate::IPC::WindAdvancedSync) async fn BroadcastRealTimeUpdates(&self) {
		BroadcastRealTimeUpdates::Fn(self).await
	}
}
