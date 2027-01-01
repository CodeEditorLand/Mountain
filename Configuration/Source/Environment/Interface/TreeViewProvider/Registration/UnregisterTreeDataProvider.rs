//! # LibraryMountain::Environment::Interface::TreeViewProvider::Registration::UnregisterTreeDataProvider: provider unregistration
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>) -> Result<(), Error_Common::Enum>`:
//!   removes the view from `ActiveTreeViews` and emits `TreeViewDispose` with
//!   `{viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not verify that a view exists on unregistration; the removal result
//!   is ignored and `TreeViewDispose` is emitted regardless.

/// Unregisters a tree data provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Unregistering data provider for view: {}",

		view_identifier
	);

	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.remove(&view_identifier);

	#[cfg(feature = "ReactorSurfaceState")]
	env.ApplicationState.Feature.TreeViews.Remove(&view_identifier).await;

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewDispose.AsStr(),

			json!({ "viewId": view_identifier }),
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
