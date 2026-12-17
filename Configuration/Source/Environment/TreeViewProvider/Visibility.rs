//! # Mountain::Environment::TreeViewProvider::Visibility
//!
//! ## What this is
//!
//! Tree-view visibility and refresh helpers: `RevealTreeItem` emits
//! `TreeViewReveal` with `{viewId, itemHandle, options}` and
//! `RefreshTreeView` emits `TreeViewRefresh` with `{viewId, itemsToRefresh}`.
//!
//! ## What it refuses
//!
//! - Emission failures: `Common::Enum::UserInterfaceInteraction`.

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::dev_log;

/// Reveals a specific item in the tree view by notifying the UI.
pub(super) async fn RevealTreeItem(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	item_handle:String,

	options:serde_json::Value,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Revealing item '{}' in view '{}'",
		item_handle,
		view_identifier
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewReveal.AsStr(),

			json!({ "viewId": view_identifier, "itemHandle": item_handle, "options": options }),
		)
		.map_err(|Error| Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() })
}

/// Refreshes the tree view by notifying the UI.
pub(super) async fn RefreshTreeView(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	items_to_refresh:Option<serde_json::Value>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Refreshing view '{}'",
		view_identifier
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewRefresh.AsStr(),
			json!({ "viewId": view_identifier, "itemsToRefresh": items_to_refresh }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})
}
