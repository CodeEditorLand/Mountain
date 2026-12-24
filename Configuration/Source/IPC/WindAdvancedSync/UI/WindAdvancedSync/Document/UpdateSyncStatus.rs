use super::*;

impl Struct {

	/// Update sync status
	pub(in crate::IPC::WindAdvancedSync) async fn UpdateSyncStatus(&self) { UpdateSyncStatus::Fn(self).await }
}
