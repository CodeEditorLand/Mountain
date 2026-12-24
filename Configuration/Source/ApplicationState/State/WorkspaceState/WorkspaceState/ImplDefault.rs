//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::ImplDefault: ImplDefault

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Workspace::Struct as Workspace;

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
