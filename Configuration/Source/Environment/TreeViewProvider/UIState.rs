//! # Mountain::Environment::TreeViewProvider::UIState: tree-view UI property updates
//!
//! ## Contract
//!
//! - `SetTreeViewMessage(<Environment>, <ViewIdentifier>, <Message>) ->
//!   Result<(), Error_Common::Enum>`: updates `ActiveTreeViews` `Message` and
//!   emits `TreeViewSetMessage` with `{message, viewId}`.
//! - `SetTreeViewTitle(<Environment>, <ViewIdentifier>, <Title>, <Description>)
//!   -> Result<(), Error_Common::Enum>`: updates `Title` and `Description` and
//!   emits `TreeViewSetTitle` with `{description, title, viewId}`.
//! - `SetTreeViewBadge(<Environment>, <ViewIdentifier>, <Badge>) -> Result<(),
//!   Error_Common::Enum>`: stores `Badge.to_string()` via `SetBadge` when
//!   `Some` and emits `TreeViewSetBadge` with `{badge, viewId}`.
//! - Refuses an emit failure with
//!   `Error_Common::Enum::UserInterfaceInteraction` (mechanism: `map_err`); a
//!   `SetBadge` failure is logged and does not fail the call (mechanism:
//!   `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not create a view or report a missing view: `update` on an absent key
//!   is a no-op and the event still emits.
//! - Does not clear a stored badge when `Badge` is `None`; only the event is
//!   emitted.
//! - Does not return a badge-set failure to the caller.

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::{Environment::Utility, dev_log};

/// Updates the tree view message displayed in the UI.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn SetTreeViewMessage(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	message:Option<String>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting message for view '{}': {:?}",
		view_identifier,
		message
	);

	env.ApplicationState.Feature.TreeViews.ActiveTreeViews.update(
		&view_identifier,
		|_, view_state| {
			view_state.Message = message.clone();
		},
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetMessage.AsStr(),
			json!({ "message": message, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view message: {}", Error),
			}
		})
}

/// Updates the tree view's title and description.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails.
pub(super) async fn SetTreeViewTitle(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	title:Option<String>,

	description:Option<String>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting title/description for view '{}': {:?} {:?}",
		view_identifier,
		title,
		description
	);

	env.ApplicationState.Feature.TreeViews.ActiveTreeViews.update(
		&view_identifier,
		|_, view_state| {
			view_state.Title = title.clone();

			view_state.Description = description.clone();
		},
	);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetTitle.AsStr(),
			json!({
				"description": description,
				"title": title,
				"viewId": view_identifier,
			}),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view title: {}", Error),
			}
		})
}

/// Sets a badge on the tree view.
///
/// # Errors
///
/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit fails;
/// a `SetBadge` failure is only logged.
pub(super) async fn SetTreeViewBadge(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	badge:Option<serde_json::Value>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting badge for view '{}': {:?}",
		view_identifier,
		badge
	);

	// Update the stored badge; a failure is logged, not returned.
	env.ApplicationState.Feature.TreeViews.ActiveTreeViews.update(
		&view_identifier,
		|_, view_state| {
			// Store the badge as its JSON string form.
			match &badge {
				Some(badge_value) => {
					let badge_str = badge_value.to_string();

					match view_state.SetBadge(badge_str) {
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

	// Emit to frontend
	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetBadge.AsStr(),
			json!({ "badge": badge, "viewId": view_identifier }),
		)
		.map_err(|Error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view badge: {}", Error),
			}
		})
}
