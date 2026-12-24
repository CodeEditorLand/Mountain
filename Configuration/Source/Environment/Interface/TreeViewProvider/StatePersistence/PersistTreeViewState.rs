//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::PersistTreeViewState: state persistence
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: reads `ActiveTreeViews` and returns `{Badge,
//!   CanSelectMany, Description, HasHandleDrag, HasHandleDrop, IsVisible,
//!   Message, Title, ViewIdentifier}` JSON.
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (mechanism: `Option`/`match`
//!   on the `read` result).
//!
//! ## Limits
//!
//! - Does not persist tree items or per-item state.

use Common::{Error::Common as Error_Common};
use serde_json::json;

use crate::dev_log;

/// Persists the current state of a tree view as JSON.
///
/// # Errors
///
/// Returns `Error_Common::Enum::TreeViewProviderNotFound` when the view is
/// absent.
pub(in crate::Environment::Interface::TreeViewProvider) async fn Fn(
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
				"Badge": view.Badge,
				"CanSelectMany": view.CanSelectMany,
				"Description": view.Description,
				"HasHandleDrag": view.HasHandleDrag,
				"HasHandleDrop": view.HasHandleDrop,
				"IsVisible": view.IsVisible,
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
