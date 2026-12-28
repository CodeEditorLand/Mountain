//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Snapshot: Snapshot

/// Immutable snapshot of the workspace aggregate.
///
/// The actor replaces the whole snapshot on every write; readers borrow the
/// latest published `Arc<Struct>` and clone only the field they need.
#[derive(Clone)]
pub struct Struct {

	/// Currently open workspace folders.
	pub(crate) WorkSpaceFolders:Vec<WorkSpaceFolderStateDTO>,

	/// Whether the workspace is trusted.
	pub(crate) IsTrusted:bool,

	/// Path to the workspace configuration file (if any).
	pub(crate) WorkSpaceConfigurationPath:Option<std::path::PathBuf>,

	/// Main window presentation state.
	pub(crate) WindowState:WindowStateDTO,

	/// Currently active document URI.
	pub(crate) ActiveDocumentURI:Option<String>,
}

impl Struct {

	/// Empty workspace aggregate: no folders, untrusted, no configuration path,
	/// default window state and no active document.
	pub fn new() -> Self {
		Self {
			WorkSpaceFolders:Vec::new(),

			IsTrusted:false,

			WorkSpaceConfigurationPath:None,

			WindowState:WindowStateDTO::default(),

			ActiveDocumentURI:None,
		}
	}
}

use crate::ApplicationState::DTO::{
	Surface::WindowStateDTO::Struct as WindowStateDTO,
	Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
};
