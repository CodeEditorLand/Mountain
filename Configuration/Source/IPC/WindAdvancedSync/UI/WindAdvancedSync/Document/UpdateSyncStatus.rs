//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::UpdateSyncStatus: update sync status

impl UIWindAdvancedSync {
	/// Update sync status
	pub(in crate::IPC::WindAdvancedSync) async fn UpdateSyncStatus(&self) {
		crate::IPC::WindAdvancedSync::Operations::UpdateSyncStatus::Fn(self)
			.await
	}
}

use super::*;
