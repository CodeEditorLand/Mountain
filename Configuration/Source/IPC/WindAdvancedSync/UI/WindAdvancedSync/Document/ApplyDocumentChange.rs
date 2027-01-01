impl UIWindAdvancedSync {
	/// Apply document change
	pub(in crate::IPC::WindAdvancedSync) async fn ApplyDocumentChange(
		&self,

		change: DocumentChange,
	) -> Result<(), String> {
		crate::IPC::WindAdvancedSync::Operations::ApplyDocumentChange::Fn(
			self, change,
		)
		.await
	}
}

use super::*;
