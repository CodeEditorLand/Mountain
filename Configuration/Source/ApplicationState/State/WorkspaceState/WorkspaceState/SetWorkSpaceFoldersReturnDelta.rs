//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWorkSpaceFoldersReturnDelta: SetWorkSpaceFoldersReturnDelta

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;

impl Struct {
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
		let mut guard = self.Inner.lock();

		let Old = guard.WorkSpaceFolders.clone();

		let OldURIs:std::collections::HashSet<String> =
			Old.iter().map(|F| F.URI.to_string()).collect();

		let NewURIs:std::collections::HashSet<String> =
			folders.iter().map(|F| F.URI.to_string()).collect();

		let Added:Vec<WorkSpaceFolderStateDTO> = folders
			.iter()
			.filter(|F| !OldURIs.contains(&F.URI.to_string()))
			.cloned()
			.collect();

		let Removed:Vec<WorkSpaceFolderStateDTO> = Old
			.iter()
			.filter(|F| !NewURIs.contains(&F.URI.to_string()))
			.cloned()
			.collect();

		guard.WorkSpaceFolders = folders;

		dev_log!(
			"workspaces",
			"[WorkspaceState] Workspace folders updated ({} folders, +{} -{})",
			guard.WorkSpaceFolders.len(),
			Added.len(),
			Removed.len()
		);

		(Added, Removed)
	}
}
