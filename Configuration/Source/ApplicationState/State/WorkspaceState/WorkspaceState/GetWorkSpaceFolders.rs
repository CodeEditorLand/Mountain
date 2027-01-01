//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWorkSpaceFolders: GetWorkSpaceFolders

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

	/// Gets all workspace folders.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.Inner.lock().WorkSpaceFolders.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Gets all workspace folders from the latest immutable workspace
	/// snapshot.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.Handle.Read(|Snapshot| Snapshot.WorkSpaceFolders.clone())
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
