//! # LibraryMountain::Environment::Interface::TreeViewProvider::Events::OnTreeSelectionChanged: selection event
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <SelectedHandles>) -> Result<(),
//!   Error_Common::Enum>`: logs and emits `TreeViewSelectionChanged` with
//!   `{selectedHandles, viewId}`.
//! - Persists the ordered selection in `TreeViewStateDTO` through the owning
//!   `TreeViews` state (`SetSelection`).
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` (matching upstream
//!   `$setSelectionAndFocus` throwing `NoTreeViewError`) and an emit failure
//!   with `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`
//!   on the `emit` `Result`).
//!
//! ## Limits
//!
//! - Does not validate that selected handles name known tree items; the
//!   supplied ordered list is recorded as-is.

/// Handles tree selection changes and emits `TreeViewSelectionChanged`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(crate) async fn Fn(
	env: &crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier: String,

	selected_handles: Vec<String>,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Selection changed in view '{}': {} items selected",
		view_identifier,
		selected_handles.len()
	);

	if !env.ApplicationState.Feature.TreeViews.Contains(&view_identifier) {
		return Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
			ViewIdentifier: view_identifier,
		});
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState
		.Feature
		.TreeViews
		.SetSelection(&view_identifier, selected_handles.clone());

	#[cfg(feature = "ReactorSurfaceState")]
	env.ApplicationState
		.Feature
		.TreeViews
		.SetSelection(&view_identifier, selected_handles.clone())
		.await;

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
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: format!(
					"Failed to emit selection changed event: {}",
					Error
				),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::dev_log;
