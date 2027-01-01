impl UIWindAdvancedSync {

	/// Synchronize documents between Wind and Mountain
	pub(in crate::IPC::WindAdvancedSync) async fn SynchronizeDocuments(&self) {
		crate::IPC::WindAdvancedSync::Operations::SynchronizeDocuments::Fn(self)
			.await
	}
}

use super::*;
