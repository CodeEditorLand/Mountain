//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWindowState: GetWindowState

impl Struct {
	/// Gets the window state.
	pub fn GetWindowState(&self) -> WindowStateDTO {
		self.Inner.lock().WindowState.clone()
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
