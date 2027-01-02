//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::GetPendingChanges: get pending document changes

impl UIWindAdvancedSync {
	/// Get pending document changes
	pub(in crate::IPC::WindAdvancedSync) async fn GetPendingChanges(
		&self,
	) -> Vec<DocumentChange> {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			M!(Locked(self.document_sync))
				.pending_changes
				.values()
				.flatten()
				.cloned()
				.collect()
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.document_sync.PendingChanges()
		}
	}
}

use super::*;
