//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWorkSpaceFoldersReturnDelta: SetWorkSpaceFoldersReturnDelta

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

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

		let OldURIs:BBTreeSet<String> =
			Old.iter().map(|F| F.URI.to_string()).collect();

		let NewURIs:BBTreeSet<String> =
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

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Atomically replace the workspace folders and return the (added, removed)
	/// delta. `added` contains every folder present in the new list but not the
	/// old one; `removed` contains every folder present in the old list but not
	/// the new. Comparison is by URI, so re-indexing does not produce spurious
	/// add/remove pairs.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `ReplaceFolders` command to the workspace-state reactor, which computes
	/// the URI-based delta against its owned previous list, publishes the new
	/// immutable snapshot and replies with the delta. The default mode
	/// signature is the synchronous locked replacement returning the delta.
	pub async fn SetWorkSpaceFoldersReturnDelta(
		&self,

		folders:Vec<WorkSpaceFolderStateDTO>,
	) -> (Vec<WorkSpaceFolderStateDTO>, Vec<WorkSpaceFolderStateDTO>) {
		let Count = folders.len();

		let (Added, Removed) = self.Handle.ReplaceFolders(folders).await;

		dev_log!(
			"workspaces",

			"[WorkspaceState] Workspace folders updated ({} folders, +{} -{})",

			Count,

			Added.len(),

			Removed.len()
		);

		(Added, Removed)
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
			Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,
	},
	dev_log,
};

use bbtree::unsync::BBTreeSet;
