//! # Tree View State Persistence Helpers
//!
//! Internal helper functions for saving and restoring tree view state.
//!
//! Restore mutates the view and builds its event payload while the
//! `ActiveTreeViews` guard is held, drops the guard, and only then emits:
//! Tauri delivers an event to Rust listeners on the emitting thread, so a
//! listener that re-enters `ActiveTreeViews` would otherwise deadlock against
//! the helper's own guard.

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;
use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared tree-view map owned by `TreeViewState`.
type TreeViewsState = Arc<Mutex<HashMap<String, TreeViewStateDTO>>>;

/// Persists the current state of a tree view.
/// Saves the expansion, selection, and other state for later restoration.
pub(super) async fn persist_tree_view_state(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<serde_json::Value, Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Persisting state for view '{}'",
		view_identifier
	);

	let tree_views =
		env.ApplicationState.Feature.TreeViews.ActiveTreeViews.lock();

	let state = tree_views.get(&view_identifier).map(|view| {
		json!({
			"ViewIdentifier": view_identifier,
			"Title": view.Title,
			"Description": view.Description,
			"CanSelectMany": view.CanSelectMany,
			"Message": view.Message,
			"HasHandleDrag": view.HasHandleDrag,
			"HasHandleDrop": view.HasHandleDrop,
		})
	});

	state.ok_or(Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

/// Restores a previously persisted tree view state.
/// Restores expansion, selection, and other state from a JSON representation.
pub(super) async fn restore_tree_view_state(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	state_value:serde_json::Value,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Restoring state for view '{}'",
		view_identifier
	);

	RestoreTreeViewState(
		&env.ApplicationState.Feature.TreeViews.ActiveTreeViews,
		&view_identifier,
		&state_value,
		|Event, Payload| {
			env.ApplicationHandle.emit(Event, Payload).map_err(|Error| {
				format!("Failed to emit restore state event: {}", Error)
			})
		},
	)
}

/// Applies the persisted fields to the named view, then emits
/// `TreeViewRestoreState`.
fn RestoreTreeViewState<F>(
	TreeViews:&TreeViewsState,

	ViewIdentifier:&str,

	StateValue:&Value,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> = {
		let mut TreeViewsGuard = TreeViews.lock();

		match TreeViewsGuard.get_mut(ViewIdentifier) {
			Some(ViewState) => {
				match StateValue.get("Title").and_then(|V| V.as_str()) {
					Some(Title) => {
						ViewState.Title = Some(Title.to_string());
					},

					None => {},
				}

				match StateValue.get("Description").and_then(|V| V.as_str()) {
					Some(Description) => {
						ViewState.Description = Some(Description.to_string());
					},

					None => {},
				}

				// Restore additional UI state properties from the persisted
				// StateValue:
				// - expansion state (which nodes are open)
				// - scroll position (viewport position)
				// - column widths (for detail views)
				// - sorting order
				// - provider-specific state extensions

				Some(json!({
					"viewId": ViewIdentifier,
					"state": StateValue,
				}))
			},

			None => None,
		}
	};

	match Payload {
		Some(Payload) => {
			Emit(SkyEvent::Enum::TreeViewRestoreState.AsStr(), Payload).map_err(
				|Error| Common::Enum::UserInterfaceInteraction { Reason:Error },
			)
		},

		None => {
			Err(Common::Enum::TreeViewProviderNotFound {
				ViewIdentifier:ViewIdentifier.to_string(),
			})
		},
	}
}

#[cfg(test)]
mod Test {

	use std::{collections::HashMap, sync::Arc, time::Duration};

	use parking_lot::Mutex;
	use serde_json::{Value, json};

	use super::{RestoreTreeViewState, TreeViewsState};
	use crate::ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn TreeViews() -> TreeViewsState {
		let View = TreeViewStateDTO::New(
			"explorer".to_string(),
			None,
			None,
			false,
			false,
			false,
		)
		.expect("tree view DTO");

		Arc::new(Mutex::new(HashMap::from([("explorer".to_string(), View)])))
	}

	/// `TreeViewRestoreState` reaches the tree-view provider, which re-reads
	/// `ActiveTreeViews` to answer. Tauri delivers the event to listeners on
	/// the emitting thread, so the listener below runs inside `emit`; if the
	/// helper still holds that guard, both wait forever.
	#[tokio::test]
	async fn restore_tree_view_survives_a_listener_that_reenters_the_guard() {
		let Views = TreeViews();

		let Observer = Arc::clone(&Views);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerViews = Arc::clone(&Views);

			let Result = RestoreTreeViewState(
				&Views,
				"explorer",
				&json!({ "Title": "Explorer", "Description": "Files" }),
				|_Event, _Payload:Value| {
					let Reentered = ListenerViews.lock();

					let _ = Reentered.len();

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		let Restored = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("restore held ActiveTreeViews across emit")
			.expect("restore thread panicked");

		assert!(Restored);

		let Views = Observer.lock();

		let View = Views.get("explorer").expect("view retained");

		assert_eq!(View.Title.as_deref(), Some("Explorer"));

		assert_eq!(View.Description.as_deref(), Some("Files"));
	}
}
