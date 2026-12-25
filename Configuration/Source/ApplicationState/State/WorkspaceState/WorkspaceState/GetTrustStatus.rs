//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetTrustStatus: GetTrustStatus

impl Struct {
	/// Gets the current workspace trust status.
	pub fn GetTrustStatus(&self) -> bool {
		self.IsTrusted.load(AtomicOrdering::Relaxed)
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
			Surface::WindowStateDTO::Struct as WindowStateDTO,
			Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		},
		State::WorkspaceState::WorkspaceState::Struct,
	},
	dev_log,
};
