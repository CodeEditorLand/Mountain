//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::RestoreTreeViewState: state restore
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <StateValue>) -> Result<(),
//!   Error_Common::Enum>`: applies persisted fields through
//!   `RestoreTreeViewStateWith::Fn`, then emits `TreeViewRestoreState` with
//!   `{state, viewId}` after dropping the guard.
//! - Refuses an unknown view with
//!   `Error_Common::Enum::TreeViewProviderNotFound` and an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Restores only the view-level fields listed by `RestoreTreeViewStateWith`.

/// Restores `Title` and `Description` from a persisted state value and emits
/// `TreeViewRestoreState`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::TreeViewProviderNotFound` when the view is
/// absent, and `Error_Common::Enum::UserInterfaceInteraction` when the emit
/// fails.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	state_value:serde_json::Value,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Restoring state for view '{}'",

		view_identifier
	);

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		super::RestoreTreeViewStateWith::Fn(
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

	#[cfg(feature = "ReactorSurfaceState")]
	{
		super::RestoreTreeViewStateWith::Fn(
			&env.ApplicationState.Feature.TreeViews,

			&view_identifier,

			&state_value,

			|Event, Payload| {
				env.ApplicationHandle.emit(Event, Payload).map_err(|Error| {
					format!("Failed to emit restore state event: {}", Error)
				})
			},
		)
		.await
	}
}

use Common::Error::Common as Error_Common;

use tauri::Emitter;

use crate::dev_log;
