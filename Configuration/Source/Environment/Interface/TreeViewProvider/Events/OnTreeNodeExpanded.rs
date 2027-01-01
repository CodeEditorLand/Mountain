//! # LibraryMountain::Environment::Interface::TreeViewProvider::Events::OnTreeNodeExpanded: node expansion event
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <ElementHandle>, <Expanded>) ->
//!   Result<(), Error_Common::Enum>`: logs and emits `TreeViewNodeExpanded`
//!   with `{elementHandle, expanded, viewId}`.
//! - Persists the per-item expansion state in `TreeViewStateDTO` through the
//!   owning `TreeViews` state (`SetExpanded`).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (matching upstream
//!   `$setExpanded` throwing `NoTreeViewError`) and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err` on
//!   the `emit` `Result`).
//!
//! ## Limits
//!
//! - Does not verify that `ElementHandle` names a known tree item; expansion is
//!   recorded per supplied handle.

/// Handles tree node expansion/collapse events and emits
/// `TreeViewNodeExpanded`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier: String,

	element_handle: String,

	is_expanded: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Node '{}' in view '{}' expanded: {}",
		element_handle,
		view_identifier,
		is_expanded
	);

	if !env.ApplicationState.Feature.TreeViews.Contains(&view_identifier) {
		return Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
			ViewIdentifier: view_identifier,
		});
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState.Feature.TreeViews.SetExpanded(
		&view_identifier,
		&element_handle,
		is_expanded,
	);

	#[cfg(feature = "ReactorSurfaceState")]
	env.ApplicationState
		.Feature
		.TreeViews
		.SetExpanded(&view_identifier, &element_handle, is_expanded)
		.await;

	// Propagate to frontend
	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewNodeExpanded.AsStr(),
			json!({
				"elementHandle": element_handle,
				"expanded": is_expanded,
				"viewId": view_identifier
			}),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: format!(
					"Failed to emit node expanded event: {}",
					Error
				),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::dev_log;
