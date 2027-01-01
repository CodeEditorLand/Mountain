impl UIWindAdvancedSync {

	/// Start background synchronization task
	pub(in crate::IPC::WindAdvancedSync) async fn StartSyncTask(&self) {
		crate::IPC::WindAdvancedSync::Operations::StartSyncTask::Fn(self).await
	}
}

use super::*;
