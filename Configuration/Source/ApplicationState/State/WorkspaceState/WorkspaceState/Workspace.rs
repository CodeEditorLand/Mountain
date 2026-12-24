//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Workspace: Workspace

/// One lock's worth of workspace state: the folder list, configuration path,
/// window state and active document URI are read and written together.
pub(crate) struct Struct {
	/// Currently open workspace folders.
	pub(crate) WorkSpaceFolders:Vec<WorkSpaceFolderStateDTO>,

	/// Path to the workspace configuration file (if any).
	pub(crate) WorkSpaceConfigurationPath:Option<std::path::PathBuf>,

	/// Main window presentation state.
	pub(crate) WindowState:WindowStateDTO,

	/// Currently active document URI.
	pub(crate) ActiveDocumentURI:Option<String>,
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
