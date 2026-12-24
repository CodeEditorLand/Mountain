use super::*;

impl Struct {

	/// Synchronize documents between Wind and Mountain
	pub(in crate::IPC::WindAdvancedSync) async fn SynchronizeDocuments(&self) {
		SynchronizeDocuments::Fn(self).await
	}
}
