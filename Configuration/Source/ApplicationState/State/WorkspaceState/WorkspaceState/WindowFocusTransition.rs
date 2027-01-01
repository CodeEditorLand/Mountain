//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition: WindowFocusTransition

/// Outcome of one main-window focus event.
#[derive(Clone, Debug)]
pub struct WorkspaceStateWindowFocusTransition {
	/// Updated main-window state.
	pub State: WindowStateDTO,

	/// Whether `IsFocused` changed from the previous value.
	pub FocusedChanged: bool,

	/// Whether `IsActive` changed from the previous value.
	pub ActiveChanged: bool,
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
		State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as State,
	},
	dev_log,
};
