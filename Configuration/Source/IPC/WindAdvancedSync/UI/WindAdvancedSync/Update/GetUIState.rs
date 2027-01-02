//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Update::GetUIState: get UI state

impl UIWindAdvancedSync {
	/// Get UI state
	pub(in crate::IPC::WindAdvancedSync) async fn GetUIState(
		&self,
	) -> UIStateSynchronization {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			M!(Locked(self.ui_state_sync)).clone()
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.ui_state_sync.Read(|State| State.clone())
		}
	}
}

use super::*;
