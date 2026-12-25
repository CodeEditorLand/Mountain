impl Struct {
	/// Get pending updates
	pub(in crate::IPC::WindAdvancedSync) async fn GetPendingUpdates(
		&self,
	) -> Vec<RealTimeUpdate> {
		let mut updates = M!(Locked(self.real_time_updates));

		let pending = updates.UpdateQueue.clone();

		updates.UpdateQueue.clear();

		pending
	}
}

use super::*;
