use super::*;

impl Struct {

	/// Update UI state
	pub(in crate::IPC::WindAdvancedSync) async fn UpdateUIState(
		&self,

		ui_state:UIStateSynchronization,
	) -> Result<(), String> {
		let mut sync = M!(Locked(self.ui_state_sync));

		*sync = ui_state;

		Ok(())
	}
}
