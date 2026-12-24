use super::*;

impl Struct {

	/// Broadcast updates to subscribers
	pub(in crate::IPC::WindAdvancedSync) async fn BroadcastUpdates(
		&self,

		updates:Vec<RealTimeUpdate>,
	) -> Result<(), String> {
		BroadcastUpdates::Fn(self, updates).await
	}
}
