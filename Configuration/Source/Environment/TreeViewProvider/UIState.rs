//! # Tree View UI State Helpers
//!
//! Internal helper functions for updating tree view UI properties
//! (message, title, badge).

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::json;
use tauri::Emitter;

use crate::{Environment::Utility, dev_log};

/// Updates the tree view message displayed in the UI.
pub(super) async fn set_tree_view_message(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	message:Option<String>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting message for view '{}': {:?}",
		view_identifier,
		message
	);

	{
		let mut tree_view_guard =
			env.ApplicationState.Feature.TreeViews.ActiveTreeViews.lock();

		match tree_view_guard.get_mut(&view_identifier) {
			Some(view_state) => {
				view_state.Message = message.clone();
			},

			None => {},
		}
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetMessage.AsStr(),
			json!({ "viewId": view_identifier, "message": message }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view message: {}", Error),
			}
		})
}

/// Updates the tree view's title and description.
pub(super) async fn set_tree_view_title(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	title:Option<String>,

	description:Option<String>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting title/description for view '{}': {:?} {:?}",
		view_identifier,
		title,
		description
	);

	{
		let mut tree_view_guard =
			env.ApplicationState.Feature.TreeViews.ActiveTreeViews.lock();

		match tree_view_guard.get_mut(&view_identifier) {
			Some(view_state) => {
				view_state.Title = title.clone();

				view_state.Description = description.clone();
			},

			None => {},
		}
	}

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetTitle.AsStr(),
			json!({
				"viewId": view_identifier,
				"title": title,
				"description": description,
			}),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view title: {}", Error),
			}
		})
}

/// Sets a badge on the tree view.
pub(super) async fn set_tree_view_badge(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	view_identifier:String,

	badge:Option<serde_json::Value>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[TreeViewProvider] Setting badge for view '{}': {:?}",
		view_identifier,
		badge
	);

	// Update state (badge field may need to be added to TreeViewStateDTO)
	{
		let mut tree_view_guard =
			env.ApplicationState.Feature.TreeViews.ActiveTreeViews.lock();

		match tree_view_guard.get_mut(&view_identifier) {
			Some(view_state) => {
				// Store badge in ViewState
				match &badge {
					Some(badge_value) => {
						let badge_str = badge_value.to_string();

						match view_state.SetBadge(badge_str) {
							Err(e) => {
								dev_log!(
									"extensions",
									"warn: Failed to set badge for view '{}': \
									 {}",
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

			None => {},
		}
	}

	// Emit to frontend
	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::TreeViewSetBadge.AsStr(),
			json!({ "viewId": view_identifier, "badge": badge }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction {
				Reason:format!("Failed to emit tree view badge: {}", Error),
			}
		})
}
