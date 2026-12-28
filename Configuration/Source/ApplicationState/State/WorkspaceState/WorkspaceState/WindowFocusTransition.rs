//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition: WindowFocusTransition

/// Outcome of one main-window focus event.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Updated main-window state.
	pub State:WindowStateDTO,

	/// Whether `IsFocused` changed from the previous value.
	pub FocusedChanged:bool,

	/// Whether `IsActive` changed from the previous value.
	pub ActiveChanged:bool,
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
		State::WorkspaceState::WorkspaceState::Struct as State,
	},
	dev_log,
};
