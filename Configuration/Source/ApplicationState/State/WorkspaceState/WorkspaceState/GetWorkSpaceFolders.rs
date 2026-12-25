//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWorkSpaceFolders: GetWorkSpaceFolders

impl Struct {
	/// Gets all workspace folders.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.Inner.lock().WorkSpaceFolders.clone()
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
