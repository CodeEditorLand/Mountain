//! # Mountain::Environment::WebviewProvider::Configuration
//!
//! ## What this is
//!
//! Webview configuration operations for `MountainEnvironment`:
//! `SetWebviewOptionsImpl` applies the `title` option to the webview window
//! and state then emits `WebviewOptionsChanged`; `SetWebviewHTMLImpl` stores
//! the HTML on the webview state and emits `WebviewSetHTML` with
//! `{ handle, html }` so the Sky listener can resolve the panel by handle.
//!
//! ## What it refuses
//!
//! - Unparseable options: `SerializationError`; window/emit failures:
//!   `UserInterfaceInteraction`/`IPCError`; missing window: `WebviewNotFound`
//!   (HTML) or skipped (options).

use std::collections::HashMap;

use ::Common::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Configuration operations implementation for MountainEnvironment
pub(super) async fn SetWebviewOptionsImpl(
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
			match M!(options_map |> Key("title") |> Texted) {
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
					env.ApplicationState
						.Feature
						.Webviews
						.ActiveWebviews
						.update(&handle, |_, state| {
							state.Title = title.to_string();
						});
				},

				None => {},
			}

			// Set the webview panel's icon by storing the icon path in the
			// webview state in ApplicationState.Feature.Webviews. Validate the
			// path exists, convert to appropriate format (URL or string),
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
pub(super) async fn SetWebviewHTMLImpl(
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

	// Capture the HTML on the webview state so reveal can re-serve it.
	env.ApplicationState.Feature.Webviews.SetHtml(&handle, html.clone());

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window
				.emit::<Value>(
					SkyEvent::Enum::WebviewSetHTML.AsStr(),
					json!({ "handle": handle, "html": html }),
				)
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
