//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWorkSpaceFolders: SetWorkSpaceFolders

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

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

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Sets the workspace folders.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `ReplaceFolders` command to the workspace-state reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The delta is
	/// computed by the actor and discarded here. The default mode signature is
	/// the synchronous locked replacement.
	pub async fn SetWorkSpaceFolders(
		&self,

		folders:Vec<WorkSpaceFolderStateDTO>,
	) {
		let Count = folders.len();

		let _ = self.Handle.ReplaceFolders(folders).await;

		dev_log!(
			"workspaces",

			"[WorkspaceState] Workspace folders updated ({} folders)",

			Count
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
			Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,
	},
	dev_log,
};
