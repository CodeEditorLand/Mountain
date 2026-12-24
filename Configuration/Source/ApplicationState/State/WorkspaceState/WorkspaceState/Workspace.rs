//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Workspace: Workspace

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;

/// One lock's worth of workspace state: the folder list, configuration path,
/// window state and active document URI are read and written together.
pub(super) struct Struct {
	/// Currently open workspace folders.
	WorkSpaceFolders:Vec<WorkSpaceFolderStateDTO>,

	/// Path to the workspace configuration file (if any).
	WorkSpaceConfigurationPath:Option<std::path::PathBuf>,

	/// Main window presentation state.
	WindowState:WindowStateDTO,

	/// Currently active document URI.
	ActiveDocumentURI:Option<String>,
}
