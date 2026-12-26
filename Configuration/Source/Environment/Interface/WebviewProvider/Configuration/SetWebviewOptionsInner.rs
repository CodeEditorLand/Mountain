//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration::SetWebviewOptionsInner: fn

/// Applies the parsed `title` option and emits `WebviewOptionsChanged`.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	handle:String,

	options_value:Value,
) -> Result<(), Error_Common::Enum> {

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
				Error_Common::Enum::SerializationError {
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
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:format!(
								"Failed to set Webview title: {}",

								error
							),
						}
					})?;

					// Update state
					#[cfg(not(feature = "ReactorSurfaceState"))]
					env.ApplicationState
						.Feature
						.Webviews
						.ActiveWebviews
						.update(&handle, |_, state| {
							state.Title = title.to_string();
						});

					#[cfg(feature = "ReactorSurfaceState")]
					env.ApplicationState
						.Feature
						.Webviews
						.SetTitle(&handle, title.to_string())
						.await;
				},

				None => {},
			}

			// Other options (e.g. icon) are passed to the event but not
			// applied or stored.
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
			Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit Webview options changed event: {}",

					error
				),
			}
		})?;

	Ok(())
}

use std::{collections::HashMap, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::dev_log;
