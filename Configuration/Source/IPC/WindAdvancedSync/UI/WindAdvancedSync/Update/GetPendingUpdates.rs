//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Update::GetPendingUpdates: returns pending real-time updates

impl UIWindAdvancedSync {
	/// Get pending updates
	pub(in crate::IPC::WindAdvancedSync) async fn GetPendingUpdates(
		&self,
	) -> Vec<RealTimeUpdate> {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			let mut updates = M!(Locked(self.real_time_updates));

			let pending = updates.UpdateQueue.clone();

			updates.UpdateQueue.clear();

			pending
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.real_time_updates.TakePendingUpdates().await
		}
	}
}

use super::*;
