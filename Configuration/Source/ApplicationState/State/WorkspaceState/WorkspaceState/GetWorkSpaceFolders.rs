//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWorkSpaceFolders: GetWorkSpaceFolders

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Struct {

	/// Gets all workspace folders.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.Inner.lock().WorkSpaceFolders.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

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
			Surface::WindowStateDTO::Struct as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::Struct,
	},
	dev_log,
};
