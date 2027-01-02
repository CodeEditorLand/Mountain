//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorNavigationState: mountain-side navigation and view-state bookkeeping for one live handle

/// Mountain-side navigation and view-state bookkeeping for one live handle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypesCustomEditorNavigationState {
	/// Whether the ext host accepted a custom-text-editor navigation
	/// controller for the handle.
	pub NavigationActive: bool,

	/// Whether the ext host accepted a custom-editor outline resolver for the
	/// handle.
	pub OutlineResolved: bool,

	/// Captured view-state ids the ext host owns for the handle, sorted and
	/// unique.
	pub ViewStates: Vec<u32>,
}

/// One navigation/view-state transition noted from a reverse call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
	/// `$resolveCustomEditorOutline` returned its acceptance flag.
	OutlineResolved(bool),

	/// `$resolveCustomTextEditorNavigation` returned a controller or nothing.
	NavigationResolved(bool),

	/// `$captureCustomTextEditorViewState` completed for `stateID`.
	ViewStateCaptured(u32),

	/// `$restoreCustomTextEditorViewState` completed for `stateID`.
	ViewStateRestored(u32),

	/// `$releaseCustomTextEditorViewState` completed for `stateID`.
	ViewStateReleased(u32),

	/// `$disposeCustomTextEditorNavigation` completed for the handle.
	NavigationDisposed,
}

impl TypesCustomEditorNavigationState {
	/// Clears all navigation state for a fresh resolve.
	pub fn Reset(&mut self) { *self = Self::default(); }

	/// Applies one transition; view-state ids stay sorted and unique.
	pub fn Apply(&mut self, Change: Change) {
		match Change {
			Change::OutlineResolved(Resolved) => {
				self.OutlineResolved = Resolved;
			},

			// A new navigation resolution replaces the ext host controller and
			// clears the view states owned by the previous one.
			Change::NavigationResolved(Resolved) => {
				self.NavigationActive = Resolved;

				self.ViewStates.clear();
			},

			// A capture only succeeds against a live navigation controller.
			Change::ViewStateCaptured(StateID) => {
				if self.NavigationActive && !self.ViewStates.contains(&StateID)
				{
					self.ViewStates.push(StateID);

					self.ViewStates.sort_unstable();
				}
			},

			// Restore consumes the state in the ext host; release drops it.
			Change::ViewStateRestored(StateID)
			| Change::ViewStateReleased(StateID) => {
				self.ViewStates.retain(|Each| *Each != StateID);
			},

			Change::NavigationDisposed => {
				self.NavigationActive = false;

				self.ViewStates.clear();
			},
		}
	}

	/// Serializes the bookkeeping for diagnostics.
	pub fn ToValue(&self) -> Value {
		json!({
			"active": self.NavigationActive,
			"outlineResolved": self.OutlineResolved,
			"viewStates": self.ViewStates,
		})
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{Change, TypesCustomEditorNavigationState};

	#[test]
	fn Apply_Tracks_Outline_Navigation_And_View_States() {
		let mut State = TypesCustomEditorNavigationState::default();

		assert!(!State.NavigationActive);

		assert!(State.ViewStates.is_empty());

		State.Apply(Change::OutlineResolved(true));

		assert!(State.OutlineResolved);

		assert!(!State.NavigationActive);

		// A capture without a live navigation controller is not recorded.
		State.Apply(Change::ViewStateCaptured(7));

		assert!(State.ViewStates.is_empty());

		State.Apply(Change::NavigationResolved(true));

		assert!(State.NavigationActive);

		State.Apply(Change::ViewStateCaptured(2));

		State.Apply(Change::ViewStateCaptured(1));

		State.Apply(Change::ViewStateCaptured(2));

		assert_eq!(State.ViewStates, vec![1, 2]);

		State.Apply(Change::ViewStateRestored(1));

		assert_eq!(State.ViewStates, vec![2]);

		State.Apply(Change::ViewStateReleased(2));

		assert!(State.ViewStates.is_empty());

		State.Apply(Change::ViewStateCaptured(3));

		// A new navigation resolution replaces the controller and its states.
		State.Apply(Change::NavigationResolved(true));

		assert!(State.NavigationActive);

		assert!(State.ViewStates.is_empty());

		State.Apply(Change::ViewStateCaptured(4));

		State.Apply(Change::NavigationDisposed);

		assert!(!State.NavigationActive);

		assert!(State.ViewStates.is_empty());

		// Disposing navigation leaves the separate outline surface alone.
		assert!(State.OutlineResolved);
	}

	#[test]
	fn Apply_Clears_View_States_When_Navigation_Is_Refused() {
		let mut State = TypesCustomEditorNavigationState::default();

		State.Apply(Change::NavigationResolved(true));

		State.Apply(Change::ViewStateCaptured(9));

		assert_eq!(State.ViewStates, vec![9]);

		State.Apply(Change::NavigationResolved(false));

		assert!(!State.NavigationActive);

		assert!(State.ViewStates.is_empty());
	}

	#[test]
	fn Reset_Clears_All_Navigation_State_And_Serializes() {
		let mut State = TypesCustomEditorNavigationState::default();

		State.Apply(Change::OutlineResolved(true));

		State.Apply(Change::NavigationResolved(true));

		State.Apply(Change::ViewStateCaptured(5));

		assert_eq!(
			State.ToValue(),
			json!({
				"active": true,
				"outlineResolved": true,
				"viewStates": [5],
			})
		);

		State.Reset();

		assert_eq!(State, TypesCustomEditorNavigationState::default());

		assert_eq!(
			State.ToValue(),
			json!({
				"active": false,
				"outlineResolved": false,
				"viewStates": [],
			})
		);
	}
}

use serde_json::{Value, json};
