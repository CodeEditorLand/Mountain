//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::RevealWebviewPanelInner: shows and focuses the window, marks it visible and re-serves stored HTML

/// Shows and focuses the window, marks it visible and re-serves stored HTML.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,

	_show_options_value: Value,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Revealing WebviewPanel: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window.show().map_err(|error| {
				Error_Common::ErrorCommon::UserInterfaceInteraction {
					Reason: format!("Failed to show Webview window: {}", error),
				}
			})?;

			webview_window.set_focus().map_err(|error| {
				Error_Common::ErrorCommon::UserInterfaceInteraction {
					Reason: format!(
						"Failed to focus Webview window: {}",
						error
					),
				}
			})?;

			// Update visibility state
			#[cfg(not(feature = "ReactorSurfaceState"))]
			env.ApplicationState.Feature.Webviews.ActiveWebviews.update(
				&handle,
				|_, state| {
					state.IsVisible = true;
				},
			);

			#[cfg(feature = "ReactorSurfaceState")]
			env.ApplicationState
				.Feature
				.Webviews
				.SetVisible(&handle, true)
				.await;

			// Emit visibility event
			env.ApplicationHandle
				.emit::<Value>(
					SkyEvent::Enum::WebviewRevealed.AsStr(),
					json!({ "Handle": handle }),
				)
				.map_err(|error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to emit Webview revealed event: {}",
							error
						),
					}
				})?;

			// Re-serve the stored HTML so a restored panel paints its last
			// content without waiting for the extension to set it again.
			match env.ApplicationState.Feature.Webviews.GetHTML(&handle) {
				Some(StoredHTML) if !StoredHTML.is_empty() => {
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&env.ApplicationHandle,
						SkyEvent::Enum::WebviewSetHTML.AsStr(),
						json!({ "handle": handle, "html": StoredHTML }),
					);
				},

				_ => {},
			}
		},

		None => {},
	}

	Ok(())
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{
	ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	dev_log,
};
