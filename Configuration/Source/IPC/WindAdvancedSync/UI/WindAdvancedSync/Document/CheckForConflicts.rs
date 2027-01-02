//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Document::CheckForConflicts: checks `change` for a recent-modification or conflicted-state conflict

impl UIWindAdvancedSync {
	/// Checks `change` for a recent-modification or conflicted-state conflict.
	pub(in crate::IPC::WindAdvancedSync) async fn CheckForConflicts(
		&self,

		change: &DocumentChange,
	) -> Result<(), String> {
		crate::IPC::WindAdvancedSync::Operations::CheckForConflicts::Fn(
			self, change,
		)
		.await
	}
}

use super::*;
