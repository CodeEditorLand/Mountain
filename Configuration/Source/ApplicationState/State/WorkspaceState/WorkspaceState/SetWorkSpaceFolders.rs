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

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;
