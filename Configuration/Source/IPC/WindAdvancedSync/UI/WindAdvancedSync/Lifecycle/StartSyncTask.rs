use super::*;

impl Struct {

	/// Start background synchronization task
	pub(in crate::IPC::WindAdvancedSync) async fn StartSyncTask(&self) { StartSyncTask::Fn(self).await }
}
