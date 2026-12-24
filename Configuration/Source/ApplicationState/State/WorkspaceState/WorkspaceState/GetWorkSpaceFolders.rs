//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetWorkSpaceFolders: GetWorkSpaceFolders

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;

impl Struct {
	/// Gets all workspace folders.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.Inner.lock().WorkSpaceFolders.clone()
	}
}
