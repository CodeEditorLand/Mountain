impl Struct {

	/// Calculate synchronization status
	pub(in crate::IPC::WindAdvancedSync) fn CalculateSyncStatus(
		documents:&HashMap<String, SynchronizedDocument>,
	) -> SyncStatus {
		crate::IPC::WindAdvancedSync::Operations::CalculateSyncStatus::Fn(
			documents,
		)
	}
}

use super::*;
