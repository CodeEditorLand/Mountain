//! # WebviewProvider - Configuration Operations
//!
//! Implementation of webview configuration methods for
//! [`MountainEnvironment`]
//!
//! Handles setting webview options and HTML content.

use std::collections::HashMap;

use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Configuration operations implementation for MountainEnvironment
pub(super) async fn set_webview_options_impl(
	env:&MountainEnvironment,

	handle:String,

	options_value:Value,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting options for Webview: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			let options_map:HashMap<String, Value> = serde_json::from_value(
				options_value.clone(),
			)
			.map_err(|error| {
				Common::Enum::SerializationError {
					Description:format!(
						"Failed to parse Webview options: {}",
						error
					),
				}
			})?;

			// Update title
			match options_map.get("title").and_then(|v| v.as_str()) {
				Some(title) => {
					webview_window.set_title(title).map_err(|error| {
						Common::Enum::UserInterfaceInteraction {
							Reason:format!(
								"Failed to set Webview title: {}",
								error
							),
						}
					})?;

					// Update state
					{
						let mut webview_guard = env
							.ApplicationState
							.Feature
							.Webviews
							.ActiveWebviews
							.lock();

						match webview_guard.get_mut(&handle) {
							Some(state) => {
								state.Title = title.to_string();
							},

							None => {},
						}
					}
				},

				None => {},
			}

			// Set the webview panel's icon by storing the icon path in the
			// webview state in ApplicationState.Feature.Webviews. Validate the
			// path exists, convert to appropriate format (Url or string),
			// update the UI to display the icon in the tab bar or title
			// area, and emit an event to refresh the frontend
			// representation. The icon path can be a theme-aware icon path or a
			// custom image file URI.
		},

		None => {},
	}

	// Emit options changed event
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewOptionsChanged.AsStr(),
			json!({ "Handle": handle, "Options": options_value }),
		)
		.map_err(|error| {
			Common::Enum::IPCError {
				Description:format!(
					"Failed to emit Webview options changed event: {}",
					error
				),
			}
		})?;

	Ok(())
}

/// Sets the HTML content of a Webview.
pub(super) async fn set_webview_html_impl(
	env:&MountainEnvironment,

	handle:String,

	html:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting HTML for Webview: {} ({} bytes)",
		handle,
		html.len()
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window
				.emit::<String>(SkyEvent::Enum::WebviewSetHTML.AsStr(), html)
				.map_err(|error| {
					Common::Enum::IPCError {
						Description:format!(
							"Failed to set Webview HTML: {}",
							error
						),
					}
				})?;

			Ok(())
		},

		None => Err(Common::Enum::WebviewNotFound { Handle:handle }),
	}
}
