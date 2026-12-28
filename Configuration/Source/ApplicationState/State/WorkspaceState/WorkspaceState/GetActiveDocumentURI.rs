//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetActiveDocumentURI: GetActiveDocumentURI

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Struct {

	/// Gets the currently active document URI.
	pub fn GetActiveDocumentURI(&self) -> Option<String> {
		self.Inner.lock().ActiveDocumentURI.clone()
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl Struct {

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
			Surface::WindowStateDTO::Struct as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::Struct,
	},
	dev_log,
};
