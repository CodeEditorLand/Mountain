//! # Mountain::ApplicationState::State::WorkspaceState::WorkspaceState: workspace state
//!
//! ## Contract
//!
//! - `GetTrustStatus() -> bool` / `SetTrustStatus(<Trusted>)`: read and write
//!   the workspace trust flag.
//! - `GetConfigurationPath() -> Option<PathBuf>` /
//!   `SetConfigurationPath(<Path>)`: read and write the workspace configuration
//!   path.
//! - `GetActiveDocumentURI() -> Option<String>` /
//!   `SetActiveDocumentURI(<URI>)`: read and write the active document URI.
//! - `GetWorkSpaceFolders() -> Vec<WorkSpaceFolderStateDTO>` /
//!   `SetWorkSpaceFolders(<Folders>)`: read and replace the folder list.
//! - `SetWorkSpaceFoldersReturnDelta(<Folders>) -> (<Added>, <Removed>)`:
//!   atomically replace the folder list and return the URI-based added and
//!   removed delta.
//! - `GetWindowState() -> WindowStateDTO` / `SetWindowState(<State>)`: read and
//!   write the window presentation state.
//! - `MUST` compare folders by `URI` when computing the delta, so re-indexing
//!   does not emit spurious add/remove pairs.
//!
//! ## Limits
//!
//! - In-memory only: nothing is persisted and no change event is emitted here;
//!   callers own downstream events such as `$deltaWorkSpaceFolders` and
//!   `onDidChangeWorkspaceFolders`.
//! - The trust flag uses `Relaxed` atomic ordering and provides no ordering
//!   with other memory.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering as AtomicOrdering},
};

use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::{
		WindowStateDTO::WindowStateDTO,
		WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	},
	dev_log,
};

/// Workspace state containing all workspace-related fields.
#[derive(Clone)]
pub struct State {

	/// Currently open workspace folders.
	pub WorkSpaceFolders:Arc<Mutex<Vec<WorkSpaceFolderStateDTO>>>,

	/// Path to the workspace configuration file (if any).
	pub WorkSpaceConfigurationPath:Arc<Mutex<Option<std::path::PathBuf>>>,

	/// Workspace trust status (security).
	pub IsTrusted:Arc<AtomicBool>,

	/// Main window presentation state.
	pub WindowState:Arc<Mutex<WindowStateDTO>>,

	/// Currently active document URI.
	pub ActiveDocumentURI:Arc<Mutex<Option<String>>>,
}

impl Default for State {

	/// Creates empty workspace state: no folders, no configuration path,
	/// untrusted, default window state and no active document.
	fn default() -> Self {
		dev_log!(
			"workspaces",

			"[WorkspaceState] Initializing default workspace state..."
		);

		Self {
			ActiveDocumentURI:Arc::new(Mutex::new(None)),

			IsTrusted:Arc::new(AtomicBool::new(false)),

			WindowState:Arc::new(Mutex::new(WindowStateDTO::default())),

			WorkSpaceConfigurationPath:Arc::new(Mutex::new(None)),

			WorkSpaceFolders:Arc::new(Mutex::new(Vec::new())),
		}
	}
}

impl State {

	/// Gets the current workspace trust status.
	pub fn GetTrustStatus(&self) -> bool {
		self.IsTrusted.load(AtomicOrdering::Relaxed)
	}

	/// Sets the workspace trust status.
	pub fn SetTrustStatus(&self, trusted:bool) {
		self.IsTrusted.store(trusted, AtomicOrdering::Relaxed);

		dev_log!(
			"workspaces",

			"[WorkspaceState] Trust status set to: {}",

			trusted
		);
	}

	/// Gets the workspace configuration path.
	pub fn GetConfigurationPath(&self) -> Option<std::path::PathBuf> {
		self.WorkSpaceConfigurationPath.lock().clone()
	}

	/// Sets the workspace configuration path.
	pub fn SetConfigurationPath(&self, path:Option<std::path::PathBuf>) {
		let mut guard = self.WorkSpaceConfigurationPath.lock();

		*guard = path.clone();
		dev_log!(
			"workspaces",

			"[WorkspaceState] Configuration path updated to: {:?}",

			path
		);
	}

	/// Gets the currently active document URI.
	pub fn GetActiveDocumentURI(&self) -> Option<String> {
		self.ActiveDocumentURI.lock().clone()
	}

	/// Sets the currently active document URI.
	pub fn SetActiveDocumentURI(&self, uri:Option<String>) {
		let mut guard = self.ActiveDocumentURI.lock();

		*guard = uri.clone();
		dev_log!(
			"workspaces",

			"[WorkspaceState] Active document URI updated to: {:?}",

			uri
		);
	}

	/// Gets all workspace folders.
	pub fn GetWorkSpaceFolders(&self) -> Vec<WorkSpaceFolderStateDTO> {
		self.WorkSpaceFolders.lock().clone()
	}

	/// Sets the workspace folders.
	pub fn SetWorkSpaceFolders(&self, folders:Vec<WorkSpaceFolderStateDTO>) {
		let mut guard = self.WorkSpaceFolders.lock();

		*guard = folders;
		dev_log!(
			"workspaces",

			"[WorkspaceState] Workspace folders updated ({} folders)",

			guard.len()
		);
	}

	/// Atomically replace the workspace folders and return the (added, removed)
	/// delta. `added` contains every folder present in the new list but not the
	/// old one; `removed` contains every folder present in the old list but not
	/// the new. Comparison is by URI, so re-indexing does not produce spurious
	/// add/remove pairs.
	/// Callers use the delta to drive downstream events such as
	/// `$deltaWorkSpaceFolders` (Cocoon) and `onDidChangeWorkspaceFolders`
	/// listeners inside extensions.
	pub fn SetWorkSpaceFoldersReturnDelta(
		&self,

		folders:Vec<WorkSpaceFolderStateDTO>,
	) -> (Vec<WorkSpaceFolderStateDTO>, Vec<WorkSpaceFolderStateDTO>) {
		let mut guard = self.WorkSpaceFolders.lock();

		let Old = guard.clone();

		let OldUris:std::collections::HashSet<String> =
			Old.iter().map(|F| F.URI.to_string()).collect();

		let NewUris:std::collections::HashSet<String> =
			folders.iter().map(|F| F.URI.to_string()).collect();

		let Added:Vec<WorkSpaceFolderStateDTO> = folders
			.iter()
			.filter(|F| !OldUris.contains(&F.URI.to_string()))
			.cloned()
			.collect();

		let Removed:Vec<WorkSpaceFolderStateDTO> = Old
			.iter()
			.filter(|F| !NewUris.contains(&F.URI.to_string()))
			.cloned()
			.collect();

		*guard = folders;
		dev_log!(
			"workspaces",

			"[WorkspaceState] Workspace folders updated ({} folders, +{} -{})",

			guard.len(),

			Added.len(),

			Removed.len()
		);

		(Added, Removed)
	}

	/// Gets the window state.
	pub fn GetWindowState(&self) -> WindowStateDTO {
		self.WindowState.lock().clone()
	}

	/// Sets the window state.
	pub fn SetWindowState(&self, state:WindowStateDTO) {
		let mut guard = self.WindowState.lock();

		*guard = state;
		dev_log!("workspaces", "[WorkspaceState] Window state updated");
	}
}
