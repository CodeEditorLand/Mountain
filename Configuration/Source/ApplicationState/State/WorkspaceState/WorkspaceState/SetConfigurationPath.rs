//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetConfigurationPath: SetConfigurationPath

#[cfg(not(feature = "ReactorWorkspaceState"))]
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

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

	/// Sets the workspace configuration path.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `SetConfigurationPath` command to the workspace-state reactor and
	/// awaits the reply sent after the new immutable snapshot is published.
	/// The default mode signature is the synchronous locked write.
	pub async fn SetConfigurationPath(&self, path:Option<std::path::PathBuf>) {
		self.Handle.SetConfigurationPath(path.clone()).await;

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
