//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWindowState: SetWindowState

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Struct {

	/// Sets the window state.
	pub fn SetWindowState(&self, state:WindowStateDTO) {
		self.Inner.lock().WindowState = state;

		dev_log!("workspaces", "[WorkspaceState] Window state updated");
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

	/// Sets the window state.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `SetWindowState` command to the workspace-state reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The default
	/// mode signature is the synchronous locked write.
	pub async fn SetWindowState(&self, state:WindowStateDTO) {
		self.Handle.SetWindowState(state).await;

		dev_log!("workspaces", "[WorkspaceState] Window state updated");
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering as AtomicOrdering},
};

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::{
			Surface::WindowStateDTO::Struct as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::Struct,
	},
	dev_log,
};
