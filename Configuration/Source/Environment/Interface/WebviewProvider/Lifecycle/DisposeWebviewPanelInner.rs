//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::DisposeWebviewPanelInner: closes the window, drops state and emits `WebviewDisposed`

/// Closes the window, drops state and emits `WebviewDisposed`.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Disposing WebviewPanel: {}",
		handle
	);

	// Remove message listener
	let _ = crate::Environment::Interface::WebviewProvider::Support::Messaging::Listener::RemoveWebviewMessageListenerImpl::Fn(env, &handle).await;

	// Stop the visibility monitor and drop the panel runtime state.
	super::super::Runtime::AbortVisibilityMonitor::Fn(env, &handle);

	#[cfg(not(feature = "ReactorSurfaceState"))]
	let _ = env.ApplicationState.Feature.Webviews.RemoveRuntime(&handle);

	#[cfg(feature = "ReactorSurfaceState")]
	let _ = env.ApplicationState.Feature.Webviews.RemoveRuntime(&handle).await;

	// Close the window
	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			match webview_window.close() {
				Err(error) => {
					dev_log!(
						"extensions",
						"warn: [WebviewProvider] Failed to close Webview \
						 window: {}",
						error
					);
				},

				Ok(_) => {},
			}
		},

		None => {},
	}

	// Remove state
	#[cfg(not(feature = "ReactorSurfaceState"))]
	env.ApplicationState.Feature.Webviews.ActiveWebviews.remove(&handle);

	#[cfg(feature = "ReactorSurfaceState")]
	env.ApplicationState.Feature.Webviews.Remove(&handle).await;

	// Notify frontend about Webview disposal
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewDisposed.AsStr(),
			json!({ "Handle": handle }),
		)
		.map_err(|error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Failed to emit Webview disposal event: {}",
					error
				),
			}
		})?;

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
