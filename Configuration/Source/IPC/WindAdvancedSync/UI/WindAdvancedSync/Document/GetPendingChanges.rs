impl Struct {
	/// Get pending document changes
	pub(in crate::IPC::WindAdvancedSync) async fn GetPendingChanges(
		&self,
	) -> Vec<DocumentChange> {
		M!(Locked(self.document_sync))
			.pending_changes
			.values()
			.flatten()
			.cloned()
			.collect()
	}
}

use super::*;
