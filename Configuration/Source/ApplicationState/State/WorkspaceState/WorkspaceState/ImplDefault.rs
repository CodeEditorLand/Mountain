//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::ImplDefault: ImplDefault

impl Default for Struct {
	/// Creates empty workspace state: no folders, no configuration path,
	/// untrusted, default window state (focused/active until the live window
	/// is read) and no active document.
	fn default() -> Self {
		dev_log!(
			"workspaces",
			"[WorkspaceState] Initializing default workspace state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(Workspace {
				WorkSpaceFolders:Vec::new(),

				WorkSpaceConfigurationPath:None,

				WindowState:WindowStateDTO::default(),

				ActiveDocumentURI:None,
			})),

			IsTrusted:Arc::new(AtomicBool::new(false)),
		}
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
		State::WorkspaceState::WorkspaceState::{
			Struct,
			Workspace::Struct as Workspace,
		},
	},
	dev_log,
};
