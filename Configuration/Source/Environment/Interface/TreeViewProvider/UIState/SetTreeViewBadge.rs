//! # LibraryMountain::Environment::Interface::TreeViewProvider::UIState::SetTreeViewBadge: tree-view badge update
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ViewIdentifier>, <Badge>) -> Result<(),
//!   Error_Common::Enum>`: stores `Badge.to_string()` via `SetBadge` when
//!   `Some` and emits `TreeViewSetBadge` with `{badge, viewId}`.
//! - Refuses an unknown view with `Error_Common::Enum::TreeViewProviderNotFound`
//!   (matching upstream `$setBadge` throwing `NoTreeViewError`) and an emit
//!   failure with `Error_Common::Enum::UserInterfaceInteraction` (mechanism:
//!   `map_err`); a `SetBadge` failure is logged and does not fail the call
//!   (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not create a view; the existence check precedes the state update and
//!   the event emit.
//! - Does not clear a stored badge when `Badge` is `None`; only the event is
//!   emitted.
//! - Does not return a badge-set failure to the caller.

/// Sets a badge on the tree view.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails;
/// a `SetBadge` failure is only logged.
pub(crate) async fn Fn(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	badge:Option<serde_json::Value>,
) -> Result<(), Error_Common::ErrorCommon> {

	dev_log!(
		"extensions",

		"[TreeViewProvider] Setting badge for view '{}': {:?}",

		view_identifier,

		badge
	);

	if !env.ApplicationState.Feature.TreeViews.Contains(&view_identifier) {
		return Err(Error_Common::ErrorCommon::TreeViewProviderNotFound {
			ViewIdentifier:view_identifier,
		});
	}

	// Update the stored badge; a failure is logged, not returned.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState.Feature.TreeViews.ActiveTreeViews.update(
		&view_identifier,

		|_, view_state| {
			// Store the badge as its JSON string form.
			match &badge {
				Some(badge_value) => {
					match view_state.SetBadge(badge_value.to_string()) {
						Err(e) => {
							dev_log!(
								"extensions",

								"warn: Failed to set badge for view '{}': {}",

								view_identifier,

								e
							);
						},

						Ok(_) => {},
					}
				},

				None => {},
			}
		},
	);

	#[cfg(feature = "ReactorSurfaceState")]
	{
		let ViewIDForUpdate = view_identifier.clone();

		let BadgeForUpdate = badge.clone();

		env.ApplicationState
			.Feature
			.TreeViews
			.Update(&view_identifier, move |_, view_state| {
				// Store the badge as its JSON string form.
				match &BadgeForUpdate {
					Some(badge_value) => {
						match view_state.SetBadge(badge_value.to_string()) {
							Err(e) => {
								dev_log!(
									"extensions",

									"warn: Failed to set badge for view '{}': {}",

									ViewIDForUpdate,

									e
								);
							},

							Ok(_) => {},
						}
					},

					None => {},
				}
			})
			.await;
	}

	// Emit to frontend
	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetBadge.AsStr(),

			json!({ "badge": badge, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view badge: {}", Error),
			}
		})
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::dev_log;
