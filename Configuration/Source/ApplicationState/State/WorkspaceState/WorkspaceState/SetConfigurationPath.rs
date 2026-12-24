//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetConfigurationPath: SetConfigurationPath

impl Struct {
	/// Sets the workspace configuration path.
	pub fn SetConfigurationPath(&self, path:Option<std::path::PathBuf>) {
		self.Inner.lock().WorkSpaceConfigurationPath = path.clone();

		dev_log!(
			"workspaces",
			"[WorkspaceState] Configuration path updated to: {:?}",
			path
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
