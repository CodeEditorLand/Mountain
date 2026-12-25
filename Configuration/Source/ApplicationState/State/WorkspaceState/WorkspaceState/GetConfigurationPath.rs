//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetConfigurationPath: GetConfigurationPath

impl Struct {
	/// Gets the workspace configuration path.
	pub fn GetConfigurationPath(&self) -> Option<std::path::PathBuf> {
		self.Inner.lock().WorkSpaceConfigurationPath.clone()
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
