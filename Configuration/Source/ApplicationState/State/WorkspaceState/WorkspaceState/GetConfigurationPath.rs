//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetConfigurationPath: GetConfigurationPath

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Struct {

	/// Gets the workspace configuration path.
	pub fn GetConfigurationPath(&self) -> Option<std::path::PathBuf> {
		self.Inner.lock().WorkSpaceConfigurationPath.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

	/// Gets the workspace configuration path from the latest immutable
	/// workspace snapshot.
	pub fn GetConfigurationPath(&self) -> Option<std::path::PathBuf> {
		self.Handle.Read(|Snapshot| Snapshot.WorkSpaceConfigurationPath.clone())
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
