impl UIWindAdvancedSync {

	/// Update UI state
	pub(in crate::IPC::WindAdvancedSync) async fn UpdateUIState(
		&self,

		ui_state:UIStateSynchronization,
	) -> Result<(), String> {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			let mut sync = M!(Locked(self.ui_state_sync));

			*sync = ui_state;
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.ui_state_sync.UpdateUIState(ui_state).await;
		}

		Ok(())
	}
}

use super::*;
