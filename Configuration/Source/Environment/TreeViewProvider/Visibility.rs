//! # LibraryMountain::Environment::TreeViewProvider::Visibility: tree-view reveal and refresh
//!
//! ## Contract
//!
//! - `RevealTreeItem(<Environment>, <ViewIdentifier>, <ItemHandle>, <Options>)
//!   -> Result<(), Error_Common::Enum>`: emits `TreeViewReveal` with
//!   `{itemHandle, options, viewId}`.
//! - `RefreshTreeView(<Environment>, <ViewIdentifier>, <ItemsToRefresh>) ->
//!   Result<(), Error_Common::Enum>`: emits `TreeViewRefresh` with
//!   `{itemsToRefresh, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not mutate `ActiveTreeViews` or verify that the view exists.

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;

/// Reveals a specific item in the tree view by notifying the UI.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn RevealTreeItem(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	item_handle:String,

	options:serde_json::Value,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Revealing item '{}' in view '{}'",

		item_handle,

		view_identifier
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewReveal.AsStr(),

			json!({ "itemHandle": item_handle, "options": options, "viewId": view_identifier }),
		)
		.map_err(|Error| Error_Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() })
}

/// Refreshes the tree view by notifying the UI.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn RefreshTreeView(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	items_to_refresh:Option<serde_json::Value>,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Refreshing view '{}'",

		view_identifier
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewRefresh.AsStr(),

			json!({ "itemsToRefresh": items_to_refresh, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
}
