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

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct as State;
