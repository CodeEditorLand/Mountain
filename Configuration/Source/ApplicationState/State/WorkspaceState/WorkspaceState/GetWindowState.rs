//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWindowState: GetWindowState

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Struct {

	/// Gets the window state.
	pub fn GetWindowState(&self) -> WindowStateDTO {
		self.Inner.lock().WindowState.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

	/// Gets the window state from the latest immutable workspace snapshot.
	pub fn GetWindowState(&self) -> WindowStateDTO {
		self.Handle.Read(|Snapshot| Snapshot.WindowState.clone())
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
