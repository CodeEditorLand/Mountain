//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Command: Command

/// Typed commands accepted by the workspace-state reactor.
pub enum Command {
	/// Replaces the folder list and replies with the URI-based
	/// `(added, removed)` delta computed against the actor-owned list.
	ReplaceFolders {
		/// Complete replacement folder list.
		folders: Vec<WorkSpaceFolderStateDTO>,

		/// Completes with the `(added, removed)` delta after the new snapshot
		/// has been published.
		reply: oneshot::Sender<(
			Vec<WorkSpaceFolderStateDTO>,
			Vec<WorkSpaceFolderStateDTO>,
		)>,
	},

	/// Replaces the workspace trust flag.
	SetTrusted {
		/// New trust value.
		trusted: bool,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces the workspace configuration path.
	SetConfigurationPath {
		/// New configuration path (or `None`).
		path: Option<std::path::PathBuf>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces the active document URI.
	SetActiveDocumentURI {
		/// New active document URI (or `None`).
		uri: Option<String>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces the whole main-window presentation state.
	SetWindowState {
		/// Complete replacement window state.
		state: WindowStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Applies one main-window focus event and replies with its transition.
	SetWindowFocused {
		/// New focus value; `IsActive` is derived from it.
		focused: bool,

		/// Completes with the transition computed against the previous
		/// actor-owned window state after the new snapshot has been published.
		reply: oneshot::Sender<WindowFocusTransition>,
	},
}

use tokio::sync::oneshot;

use crate::ApplicationState::{
	DTO::{
		Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
		Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	State::WorkspaceState::WorkspaceState::WindowFocusTransition::WorkspaceStateWindowFocusTransition as WindowFocusTransition,
};
