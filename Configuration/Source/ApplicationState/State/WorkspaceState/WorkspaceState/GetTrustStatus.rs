//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::GetTrustStatus: GetTrustStatus

impl Struct {
	/// Gets the current workspace trust status.
	pub fn GetTrustStatus(&self) -> bool {
		self.IsTrusted.load(AtomicOrdering::Relaxed)
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct;
