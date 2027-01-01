//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetActiveDocumentURI: GetActiveDocumentURI

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

	/// Gets the currently active document URI.
	pub fn GetActiveDocumentURI(&self) -> Option<String> {
		self.Inner.lock().ActiveDocumentURI.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Gets the currently active document URI from the latest immutable
	/// workspace snapshot.
	pub fn GetActiveDocumentURI(&self) -> Option<String> {
		self.Handle.Read(|Snapshot| Snapshot.ActiveDocumentURI.clone())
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
