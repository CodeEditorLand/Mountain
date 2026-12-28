impl Struct {

	/// Spawns the document, UI-state and real-time update sync loops.
	pub async fn StartSynchronization(self: Arc<Self>) -> Result<(), String> {
		dev_log!(
			"ipc",

			"[WindAdvancedSync] Starting document/UI/update sync loops"
		);

		let Documents = self.clone();

		tokio::spawn(async move { Documents.SynchronizeDocuments().await });

		let UI = self.clone();

		tokio::spawn(async move { UI.SynchronizeUIState().await });

		let Updates = self.clone();

		tokio::spawn(async move { Updates.BroadcastRealTimeUpdates().await });

		Ok(())
	}
}

use super::*;
