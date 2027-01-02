//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::SynchronizeUIState: synchronize UI state

impl UIWindAdvancedSync {
	/// Synchronize UI state
	pub(in crate::IPC::WindAdvancedSync) async fn SynchronizeUIState(&self) {
		let mut interval = interval(Duration::from_secs(1));

		loop {
			interval.tick().await;

			dev_log!(
				"ipc-verbose",
				"[WindAdvancedSync] Synchronizing UI state"
			);

			// Get UI state from Wind
			let ui_state = self.GetUIState().await;

			// Update Mountain's UI state
			match self.UpdateUIState(ui_state).await {
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [WindAdvancedSync] Failed to update UI state: \
						 {}",
						e
					);
				},

				Ok(_) => {},
			}
		}
	}
}

use super::*;
