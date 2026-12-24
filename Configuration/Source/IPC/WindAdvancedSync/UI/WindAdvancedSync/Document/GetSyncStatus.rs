use super::*;

impl Struct {

	/// Get sync status
	pub async fn GetSyncStatus(&self) -> SyncStatus {
		M!(Locked(self.document_sync)).sync_status.clone()
	}
}
