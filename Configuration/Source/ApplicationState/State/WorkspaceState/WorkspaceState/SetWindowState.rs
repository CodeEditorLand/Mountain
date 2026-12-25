//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWindowState: SetWindowState

impl Struct {
	/// Sets the window state.
	pub fn SetWindowState(&self, state:WindowStateDTO) {
		self.Inner.lock().WindowState = state;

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
