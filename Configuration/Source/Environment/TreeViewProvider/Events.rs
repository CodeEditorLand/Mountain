//! # LibraryMountain::Environment::TreeViewProvider::Events: tree-view interaction events
//!
//! ## Contract
//!
//! - `OnTreeNodeExpanded(<Environment>, <ViewIdentifier>, <ElementHandle>,
//!   <Expanded>) -> Result<(), Error_Common::Enum>`: logs and emits
//!   `TreeViewNodeExpanded` with `{elementHandle, expanded, viewId}`.
//! - `OnTreeSelectionChanged(<Environment>, <ViewIdentifier>,
//!   <SelectedHandles>) -> Result<(), Error_Common::Enum>`: logs and emits
//!   `TreeViewSelectionChanged` with `{selectedHandles, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err` on
//!   the `emit` `Result`).
//!
//! ## Limits
//!
//! - Does not persist expansion or selection state in `TreeViewStateDTO`.
//! - Does not verify that the view exists before emitting.

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;

/// Handles tree node expansion/collapse events and emits
/// `TreeViewNodeExpanded`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn OnTreeNodeExpanded(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	element_handle:String,

	is_expanded:bool,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Node '{}' in view '{}' expanded: {}",

		element_handle,

		view_identifier,

		is_expanded
	);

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
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit node expanded event: {}", Error),
			}
		})
}

/// Handles tree selection changes and emits `TreeViewSelectionChanged`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn OnTreeSelectionChanged(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	selected_handles:Vec<String>,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Selection changed in view '{}': {} items selected",

		view_identifier,

		selected_handles.len()
	);

	// Propagate to frontend
	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSelectionChanged.AsStr(),

			json!({
				"selectedHandles": selected_handles,
				"viewId": view_identifier
			}),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!(
					"Failed to emit selection changed event: {}",

					Error
				),
			}
		})
}
