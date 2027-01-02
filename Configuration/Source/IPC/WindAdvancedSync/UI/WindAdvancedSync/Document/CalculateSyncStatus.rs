//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::CalculateSyncStatus: calculate synchronization status

impl UIWindAdvancedSync {
	/// Calculate synchronization status
	pub(in crate::IPC::WindAdvancedSync) fn CalculateSyncStatus(
		documents: &BBTreeMap<String, SynchronizedDocument>,
	) -> SyncStatus {
		crate::IPC::WindAdvancedSync::Operations::CalculateSyncStatus::Fn(
			documents,
		)
	}
}

use bbtree::unsync::BBTreeMap;

use super::*;
