//! # LibraryMountain::Environment::TreeViewProvider::StatePersistence: tree-view state persistence
//!
//! ## Contract
//!
//! - `PersistTreeViewState(<Environment>, <ViewIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: reads `ActiveTreeViews` and returns `{CanSelectMany,
//!   Description, HasHandleDrag, HasHandleDrop, Message, Title,
//!   ViewIdentifier}` JSON.
//! - `RestoreTreeViewState(<Environment>, <ViewIdentifier>, <StateValue>) ->
//!   Result<(), Error_Common::Enum>`: applies persisted `Title` and
//!   `Description` under the map update guard, then emits
//!   `TreeViewRestoreState` with `{state, viewId}` after dropping the guard.
//! - `MUST NOT` hold the `ActiveTreeViews` guard across the emit; a listener
//!   may re-read the map (covered by the re-entrancy test).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism:
//!   `Option`/`match` on the `read`/`update` result), and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Restores only `Title` and `Description`; expansion, selection, scroll
//!   position, column widths, sorting and provider-specific state are neither
//!   saved nor applied.
//! - Does not persist `CanSelectMany`, the drag/drop flags or `Message` back on
//!   restore.

use std::sync::Arc;

use bbtree::BBTreeMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared `ActiveTreeViews` map.
type TreeViewsState = Arc<BBTreeMap<String, TreeViewStateDTO>>;

/// Persists the current state of a tree view as JSON.
///
/// # Errors
///
/// Returns `Error_Common::Enum::TreeViewProviderNotFound` when the view is
/// absent.
pub(super) async fn PersistTreeViewState(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<serde_json::Value, Error_Common::Enum> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Persisting state for view '{}'",

		view_identifier
	);

	let state = env.ApplicationState.Feature.TreeViews.ActiveTreeViews.read(
		&view_identifier,

		|_, view| {
			json!({
				"CanSelectMany": view.CanSelectMany,
				"Description": view.Description,
				"HasHandleDrag": view.HasHandleDrag,
				"HasHandleDrop": view.HasHandleDrop,
				"Message": view.Message,
				"Title": view.Title,
				"ViewIdentifier": view_identifier,
			})
		},
	);

	state.ok_or(Error_Common::Enum::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

/// Restores `Title` and `Description` from a persisted state value and emits
/// `TreeViewRestoreState`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::TreeViewProviderNotFound` when the view is
/// absent, and `Error_Common::Enum::UserInterfaceInteraction` when the emit
/// fails.
pub(super) async fn RestoreTreeViewState(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	state_value:serde_json::Value,
) -> Result<(), Error_Common::Enum> {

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
) -> Result<(), Error_Common::Enum>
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

			// Only Title and Description are restored; other UI state is not.
			json!({
				"state": StateValue,
				"viewId": ViewIdentifier,
			})
		});

	match Payload {
		Some(Payload) => {
			Emit(SkyEvent::Enum::TreeViewRestoreState.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
					}
				},
			)
		},

		None => {
			Err(Error_Common::Enum::TreeViewProviderNotFound {
				ViewIdentifier:ViewIdentifier.to_string(),
			})
		},
	}
}

/// Tests that restoring a view state does not hold the `ActiveTreeViews`
/// guard across the restore-state emit.
#[cfg(test)]
mod Test {
	use std::{sync::Arc, time::Duration};

	use bbtree::BBTreeMap;

	use serde_json::{Value, json};

	use super::{RestoreTreeViewState_With, TreeViewsState};

	use crate::ApplicationState::DTO::TreeViewStateDTO::TreeViewStateDTO;

	/// Upper bound on the restore call; a guard held across `emit` would hang
	/// instead of failing the suite.
	const Bound:Duration = Duration::from_secs(2);

	/// Builds a tree-view map containing one `explorer` view.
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

	/// Asserts `RestoreTreeViewState_With` completes when its emit callback
	/// re-reads the tree-view map and that the restored fields are stored.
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

				&json!({ "Description": "Files", "Title": "Explorer" }),

				|_Event, _Payload:Value| {
					let _ = ListenerViews.contains_key("explorer");

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		assert!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect("restore held ActiveTreeViews across emit")
				.expect("restore thread panicked")
		);

		assert_eq!(
			Observer
				.read("explorer", |_, View| View.Title.clone())
				.flatten()
				.as_deref(),

			Some("Explorer")
		);

		assert_eq!(
			Observer
				.read("explorer", |_, View| View.Description.clone())
				.flatten()
				.as_deref(),

			Some("Files")
		);
	}
}
