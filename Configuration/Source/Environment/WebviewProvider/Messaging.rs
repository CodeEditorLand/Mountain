//! # Mountain::Environment::WebviewProvider::Messaging
//!
//! ## What this is
//!
//! Webview message passing for `MountainEnvironment`:
//! `PostMessageToWebviewImpl` emits a `WebviewMessage` (`request`, source
//! `host`) on `WebviewPostMessage` and returns `true`/`false`;
//! `SetupWebviewMessageListenerImpl` listens for `webview-message` and forwards
//! `{handle, message}` to Cocoon as `webview.message`;
//! `RemoveWebviewMessageListenerImpl` only logs.
//!
//! ## What it refuses
//!
//! - A missing window: `false` (post) or listener skipped; emit failures:
//!   `IPCError`; notify failures: logged.

use std::collections::HashMap;

use ::Common::{Error::Common, IPC::SkyEvent};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};
use uuid::Uuid;

use super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Webview message envelope with identifier, type tag, payload, and source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebviewMessage {
	pub MessageIdentifier:String,

	pub MessageType:String,

	pub Payload:Value,

	pub Source:Option<String>,
}

/// Webview message handler context
struct WebviewMessageContext {
	Handle:String,

	SideCarIdentifier:Option<String>,

	PendingResponses:HashMap<String, tokio::sync::oneshot::Sender<Value>>,
}

/// Messaging operations implementation for MountainEnvironment. Emits the
/// `webview.postMessage` OTLP span.
pub(super) async fn PostMessageToWebviewImpl(
	env:&MountainEnvironment,

	handle:String,

	message:Value,
) -> Result<bool, Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = PostMessageToWebviewInner(env, handle.clone(), message).await;

	let Kind = match &Outcome {
		Ok(true) => "sent",

		Ok(false) => "missing",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.postMessage",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

async fn PostMessageToWebviewInner(
	env:&MountainEnvironment,

	handle:String,

	message:Value,
) -> Result<bool, Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Posting message to Webview: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			let webview_message = WebviewMessage {
				MessageIdentifier:Uuid::new_v4().to_string(),

				MessageType:"request".to_string(),

				Payload:message,

				Source:Some("host".to_string()),
			};

			webview_window
				.emit::<WebviewMessage>(
					SkyEvent::Enum::WebviewPostMessage.AsStr(),
					webview_message,
				)
				.map_err(|error| {
					Common::Enum::IPCError {
						Description:format!(
							"Failed to post message to Webview: {}",
							error
						),
					}
				})?;

			dev_log!(
				"extensions",
				"[WebviewProvider] Message sent successfully to Webview: {}",
				handle
			);

			Ok(true)
		},

		None => {
			dev_log!(
				"extensions",
				"warn: [WebviewProvider] Webview not found for message: {}",
				handle
			);

			Ok(false)
		},
	}
}

/// Sets up a message listener for a specific Webview.
///
/// When an extension iframe calls `acquireVsCodeApi().postMessage(data)`,
/// the iframe's `pre/index.html` shim fires a `webview-message` Tauri event
/// on the webview window. We forward it to Cocoon via
/// `SendNotificationToSideCar("cocoon-main", "webview.message", {handle,
/// message})` so the extension host's `onDidReceiveMessage` subscriber fires.
pub(super) async fn SetupWebviewMessageListenerImpl(
	env:&MountainEnvironment,

	handle:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Setting up message listener for Webview: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(WebviewWin) => {
			let H = handle.clone();

			WebviewWin.listen("webview-message", move |Event| {
				let H2 = H.clone();

				let RawPayload = Event.payload();

				let Parsed:Value = serde_json::from_str(RawPayload)
					.unwrap_or_else(|_| {
						// If it's not valid JSON, wrap as a string value so
						// Cocoon still receives something meaningful.
						Value::String(RawPayload.to_string())
					});

				tokio::spawn(async move {
					let Notification = serde_json::json!({
						"handle": H2,
						"message": Parsed,
					});

					match crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"webview.message".to_string(),
						Notification,
					)
					.await
					{
						Err(E) => {
							dev_log!(
								"extensions",
								"warn: [WebviewProvider] webview.message \
								 notify failed handle={}: {}",
								H2,
								E
							);
						},

						Ok(_) => {},
					}
				});
			});

			dev_log!(
				"extensions",
				"[WebviewProvider] Message listener installed for handle={}",
				handle
			);
		},

		None => {
			dev_log!(
				"extensions",
				"warn: [WebviewProvider] Webview window not found for \
				 handle={}, listener skipped",
				handle
			);
		},
	}

	Ok(())
}

/// Removes a message listener for a specific Webview.
/// Tauri's `listen` returns an unlisten closure; for simplicity we rely
/// on the webview window being destroyed (which drops all its listeners)
/// rather than storing the handle. Future work: store in a global map.
pub(super) async fn RemoveWebviewMessageListenerImpl(
	_env:&MountainEnvironment,

	handle:&str,
) {
	dev_log!(
		"extensions",
		"[WebviewProvider] Message listener unregistered for handle={}",
		handle
	);
}
