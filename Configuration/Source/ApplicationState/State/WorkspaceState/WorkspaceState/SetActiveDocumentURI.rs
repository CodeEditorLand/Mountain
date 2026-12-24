//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetActiveDocumentURI: SetActiveDocumentURI

impl Struct {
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

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;
