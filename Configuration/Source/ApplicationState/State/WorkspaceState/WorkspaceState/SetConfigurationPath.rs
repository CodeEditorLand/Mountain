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
