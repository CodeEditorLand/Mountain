//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWindowState: GetWindowState

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

	/// Gets the window state.
	pub fn GetWindowState(&self) -> WindowStateDTO {
		self.Inner.lock().WindowState.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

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
			Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,
	},
	dev_log,
};
