//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetTrustStatus: SetTrustStatus

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

	/// Sets the workspace trust status.
	pub fn SetTrustStatus(&self, trusted:bool) {
		self.IsTrusted.store(trusted, AtomicOrdering::Relaxed);

		dev_log!(
			"workspaces",

			"[WorkspaceState] Trust status set to: {}",

			trusted
		);
	}
}

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Sets the workspace trust status.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `SetTrusted` command to the workspace-state reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The default
	/// mode signature is the synchronous atomic store.
	pub async fn SetTrustStatus(&self, trusted:bool) {
		self.Handle.SetTrusted(trusted).await;

		dev_log!(
			"workspaces",

			"[WorkspaceState] Trust status set to: {}",

			trusted
		);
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
