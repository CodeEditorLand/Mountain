//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::SetWindowFocused: SetWindowFocused

#[cfg(not(feature = "ReactorWorkspaceState"))]
impl WorkspaceStateWorkspaceStateRow {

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

#[cfg(feature = "ReactorWorkspaceState")]
impl WorkspaceStateWorkspaceStateRow {

	/// Applies one main-window focus event.
	///
	/// Writes `IsFocused` and derives `IsActive` from it (the single-window
	/// active state), returning the updated state and whether each flag
	/// changed so the caller can notify the extension host only on a real
	/// transition.
	///
	/// # Reactor mode
	///
	/// Under `ReactorWorkspaceState` this is an `async fn`: it sends a typed
	/// `SetWindowFocused` command to the workspace-state reactor, which
	/// computes the transition against its owned previous window state,
	/// publishes the new immutable snapshot and replies with the transition.
	/// The default mode signature is the synchronous locked write.
	pub async fn SetWindowFocused(
		&self,

		Focused:bool,
	) -> WindowFocusTransition {
		let Transition = self.Handle.SetWindowFocused(Focused).await;

		dev_log!(
			"workspaces",

			"[WorkspaceState] Window focus set to: focused={} active={}",

			Transition.State.IsFocused,

			Transition.State.IsActive
		);

		Transition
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
		State::WorkspaceState::WorkspaceState::{
			WorkspaceStateWorkspaceStateRow,
			WorkspaceStateWorkspaceStateRow as State,
			WindowFocusTransition::WorkspaceStateWindowFocusTransition as WindowFocusTransition,
		},
	},
	dev_log,
};
