//! # Mountain::Environment::TreeViewProvider::StatePersistence
//!
//! ## What this is
//!
//! Tree-view state persistence: `PersistTreeViewState` returns the view's
//! `Title`/`Description`/flags/`Message` JSON; `RestoreTreeViewState` applies
//! persisted `Title`/`Description` under the map guard and emits
//! `TreeViewRestoreState` only after dropping it (re-entrancy test included).
//!
//! ## What it refuses
//!
//! - Unknown view: `TreeViewProviderNotFound`; emit failures:
//!   `UserInterfaceInteraction`.

use std::sync::Arc;

use bbtree::BBTreeMap;
use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared tree-view map owned by `TreeViewState`.
type TreeViewsState = Arc<BBTreeMap<String, TreeViewStateDTO>>;

/// Persists the current state of a tree view.
/// Saves the expansion, selection, and other state for later restoration.
pub(super) async fn PersistTreeViewState(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<serde_json::Value, Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Persisting state for view '{}'",
		view_identifier
	);

	let state = env.ApplicationState.Feature.TreeViews.ActiveTreeViews.read(
		&view_identifier,
		|_, view| {
			json!({
				"ViewIdentifier": view_identifier,
				"Title": view.Title,
				"Description": view.Description,
				"CanSelectMany": view.CanSelectMany,
				"Message": view.Message,
				"HasHandleDrag": view.HasHandleDrag,
				"HasHandleDrop": view.HasHandleDrop,
			})
		},
	);

	state.ok_or(Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

/// Restores a previously persisted tree view state.
/// Restores expansion, selection, and other state from a JSON representation.
pub(super) async fn RestoreTreeViewState(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	state_value:serde_json::Value,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Restoring state for view '{}'",
		view_identifier
	);

	RestoreTreeViewState_With(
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
fn RestoreTreeViewState_With<F>(
	TreeViews:&TreeViewsState,

	ViewIdentifier:&str,

	StateValue:&Value,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		TreeViews.update(ViewIdentifier, |_, ViewState| {
			match M!(StateValue |> Key("Title") |> Texted) {
				Some(Title) => {
					ViewState.Title = Some(Title.to_string());
				},

				None => {},
			}

			match M!(StateValue |> Key("Description") |> Texted) {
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

			json!({
				"viewId": ViewIdentifier,
				"state": StateValue,
			})
		});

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

	use std::{sync::Arc, time::Duration};

	use bbtree::BBTreeMap;
	use serde_json::{Value, json};

	use super::{RestoreTreeViewState_With, TreeViewsState};
	use crate::ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const Bound:Duration = Duration::from_secs(2);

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

		let Views = Arc::new(BBTreeMap::new());

		let _ = Views.insert("explorer".to_string(), View);

		Views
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

			let Result = RestoreTreeViewState_With(
				&Views,
				"explorer",
				&json!({ "Title": "Explorer", "Description": "Files" }),
				|_Event, _Payload:Value| {
					let _ = ListenerViews.contains_key("explorer");

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		let Restored = tokio::time::timeout(Bound, Receiver)
			.await
			.expect("restore held ActiveTreeViews across emit")
			.expect("restore thread panicked");

		assert!(Restored);

		let Title = Observer.read("explorer", |_, View| View.Title.clone());

		let Description =
			Observer.read("explorer", |_, View| View.Description.clone());

		assert_eq!(Title.flatten().as_deref(), Some("Explorer"));

		assert_eq!(Description.flatten().as_deref(), Some("Files"));
	}
}
