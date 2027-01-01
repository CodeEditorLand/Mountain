//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl Default for WorkspaceStateWorkspaceStateRow {
	/// Creates empty workspace state: no folders, no configuration path,
	/// untrusted, default window state (focused/active until the live window
	/// is read) and no active document.
	fn default() -> Self {
		dev_log!(
			"workspaces",
			"[WorkspaceState] Initializing default workspace state..."
		);

		Self {
			Inner: Arc::new(Mutex::new(Workspace {
				WorkSpaceFolders: Vec::new(),

				WorkSpaceConfigurationPath: None,

				WindowState: WindowStateDTO::default(),

				ActiveDocumentURI: None,
			})),

			IsTrusted: Arc::new(AtomicBool::new(false)),
		}
	}
}

/// `ReactorWorkspaceState` mode: one handle with an empty aggregate snapshot.
/// No task is spawned here, so `default()` stays valid outside a Tokio
/// runtime; the actor starts lazily on the first async write.
#[cfg(feature = "ReactorWorkspaceState")]
impl Default for WorkspaceStateWorkspaceStateRow {
	fn default() -> Self {
		dev_log!(
			"workspaces",
			"[WorkspaceState] Initializing default workspace state..."
		);

		Self { Handle: super::Reactor::Handle::Handle::new() }
	}
}

#[cfg(not(feature = "ReactorWorkspaceState"))]
use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering as AtomicOrdering},
};

#[cfg(not(feature = "ReactorWorkspaceState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorWorkspaceState"))]
use crate::{
	ApplicationState::{
		DTO::{
			Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::{
			Workspace::WorkspaceStateWorkspace as Workspace,
			WorkspaceStateWorkspaceStateRow,
		},
	},
	dev_log,
};
#[cfg(feature = "ReactorWorkspaceState")]
use crate::{
	ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,
	dev_log,
};
