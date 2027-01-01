//! # LibraryMountain::Environment::Interface::TreeViewProvider::Visibility::RefreshTreeView: refresh event
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <ItemsToRefresh>) -> Result<(),
//!   Error_Common::Enum>`: emits `TreeViewRefresh` with `{itemsToRefresh,
//!   viewId}`.
//! - Refuses an unknown view with `Error_Common::Enum::TreeViewProviderNotFound`
//!   (matching upstream `$refresh` on an unknown tree view) and an emit failure
//!   with `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not mutate `ActiveTreeViews`; the existence check precedes the emit.

/// Refreshes the tree view by notifying the UI.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	items_to_refresh:Option<serde_json::Value>,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Refreshing view '{}'",

		view_identifier
	);

	if !env.ApplicationState.Feature.TreeViews.Contains(&view_identifier) {
		return Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
			ViewIdentifier:view_identifier,
		});
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewRefresh.AsStr(),

			json!({ "itemsToRefresh": items_to_refresh, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;
