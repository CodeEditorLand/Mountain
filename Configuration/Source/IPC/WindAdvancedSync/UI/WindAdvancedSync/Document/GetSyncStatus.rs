//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::GetSyncStatus: returns the document's sync status

impl UIWindAdvancedSync {
	/// Get sync status
	pub async fn GetSyncStatus(&self) -> SyncStatus {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			M!(Locked(self.document_sync)).sync_status.clone()
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.document_sync.SyncStatus()
		}
	}
}

use super::*;
