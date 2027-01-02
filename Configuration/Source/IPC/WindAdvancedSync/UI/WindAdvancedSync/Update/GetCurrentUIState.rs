//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Update::GetCurrentUIState: get UI state

impl UIWindAdvancedSync {
	/// Get UI state
	pub async fn GetCurrentUIState(&self) -> UIStateSynchronization {
		self.GetUIState().await
	}
}

use super::*;
