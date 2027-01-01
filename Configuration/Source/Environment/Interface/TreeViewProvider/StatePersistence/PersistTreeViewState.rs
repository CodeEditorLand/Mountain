//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::PersistTreeViewState: state persistence
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: reads `ActiveTreeViews` and returns `{Badge,
//!   CanSelectMany, Description, ExpandedNodes, HasHandleDrag, HasHandleDrop,
//!   IsVisible, Message, SelectedHandles, Title, ViewIdentifier}` JSON.
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism:
//!   `Option`/`match` on the `read` result).
//!
//! ## Limits
//!
//! - Does not persist tree item children or handles; only the per-item
//!   expansion map and the ordered selection are persisted.

/// Persists the current state of a tree view as JSON.
///
/// # Errors
///
/// Returns `Error_Common::Enum::TreeViewProviderNotFound` when the view is
/// absent.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<serde_json::Value, Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Persisting state for view '{}'",

		view_identifier
	);

	let state =
		env.ApplicationState.Feature.TreeViews.Get(&view_identifier).map(
			|view| {
				let Expanded:serde_json::Map<String, serde_json::Value> = view
					.ExpandedNodes
					.iter()
					.map(|(Handle, Flag)| {
						(
							Handle.to_string(),

							serde_json::Value::Bool(*Flag),
						)
					})
					.collect();

				json!({
					"Badge": view.Badge,
					"CanSelectMany": view.CanSelectMany,
					"Description": view.Description,
					"ExpandedNodes": Expanded,
					"HasHandleDrag": view.HasHandleDrag,
					"HasHandleDrop": view.HasHandleDrop,
					"IsVisible": view.IsVisible,
					"Message": view.Message,
					"SelectedHandles": view.SelectedHandles.as_ref().clone(),
					"Title": view.Title,
					"ViewIdentifier": view_identifier.clone(),
				})
			},
		);

	state.ok_or(Error_Common::ErrorCommon::TreeViewProviderNotFound {
		ViewIdentifier:view_identifier,
	})
}

use Common::Error::Common as Error_Common;

use serde_json::json;

use crate::dev_log;
