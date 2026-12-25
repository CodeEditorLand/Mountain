impl Struct {
	/// Get UI state
	pub(in crate::IPC::WindAdvancedSync) async fn GetUIState(
		&self,
	) -> UIStateSynchronization {
		M!(Locked(self.ui_state_sync)).clone()
	}
}

use super::*;
