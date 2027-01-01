//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetActiveDocumentURI: SetActiveDocumentURI

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

	/// Sets the currently active document URI.
	pub fn SetActiveDocumentURI(&self, uri:Option<String>) {
		self.Inner.lock().ActiveDocumentURI = uri.clone();

		dev_log!(
			"workspaces",

			"[WorkspaceState] Active document URI updated to: {:?}",

			uri
		);
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Sets the currently active document URI.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `SetActiveDocumentURI` command to the workspace-state reactor and
	/// awaits the reply sent after the new immutable snapshot is published.
	/// The default mode signature is the synchronous locked write.
	pub async fn SetActiveDocumentURI(&self, uri:Option<String>) {
		self.Handle.SetActiveDocumentURI(uri.clone()).await;

		dev_log!(
			"workspaces",

			"[WorkspaceState] Active document URI updated to: {:?}",

			uri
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
