//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWindowFocused: SetWindowFocused

impl Struct {
	/// Applies one main-window focus event.
	///
	/// Writes `IsFocused` and derives `IsActive` from it (the single-window
	/// active state), returning the updated state and whether each flag
	/// changed so the caller can notify the extension host only on a real
	/// transition.
	pub fn SetWindowFocused(&self, Focused:bool) -> WindowFocusTransition {
		let mut guard = self.Inner.lock();

		let Previous = guard.WindowState.clone();

		guard.WindowState.IsFocused = Focused;

		guard.WindowState.IsActive = Focused;

		let State = guard.WindowState.clone();

		dev_log!(
			"workspaces",
			"[WorkspaceState] Window focus set to: focused={} active={}",
			State.IsFocused,
			State.IsActive
		);

		WindowFocusTransition {
			ActiveChanged:Previous.IsActive != State.IsActive,

			FocusedChanged:Previous.IsFocused != State.IsFocused,

			State,
		}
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
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct as State;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition::Struct as WindowFocusTransition;
