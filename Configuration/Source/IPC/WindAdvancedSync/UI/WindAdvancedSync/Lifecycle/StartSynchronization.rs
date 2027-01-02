//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::StartSynchronization: spawns the document, UI-state and real-time update sync loops

impl UIWindAdvancedSync {
	/// Spawns the document, UI-state and real-time update sync loops.
	pub async fn StartSynchronization(self: Arc<Self>) -> Result<(), String> {
		dev_log!(
			"ipc",
			"[WindAdvancedSync] Starting document/UI/update sync loops"
		);

		let Documents = self.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move { Documents.SynchronizeDocuments().await },
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		let UI = self.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move { UI.SynchronizeUIState().await },
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		let Updates = self.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move { Updates.BroadcastRealTimeUpdates().await },
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		Ok(())
	}
}

use super::*;
