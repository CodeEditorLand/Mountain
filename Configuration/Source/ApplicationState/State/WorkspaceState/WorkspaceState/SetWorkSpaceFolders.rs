//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWorkSpaceFolders: SetWorkSpaceFolders

impl Struct {
	/// Sets the workspace folders.
	pub fn SetWorkSpaceFolders(&self, folders:Vec<WorkSpaceFolderStateDTO>) {
		let mut guard = self.Inner.lock();

		guard.WorkSpaceFolders = folders;

		dev_log!(
			"workspaces",
			"[WorkspaceState] Workspace folders updated ({} folders)",
			guard.WorkSpaceFolders.len()
		);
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
