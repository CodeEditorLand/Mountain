//! # LibraryMountain::Environment::WebviewProvider::Messaging: webview message passing
//!
//! ## Contract
//!
//! - `PostMessageToWebviewImpl(<Environment>, <Handle>, <Message>) ->
//!   Result<bool, Error_Common::Enum>`: emits a `WebviewMessage` (`MessageType
//!   = "request"`, `Source = Some("host")`) on `WebviewPostMessage`; returns
//!   `true` when sent and `false` when the window is missing.
//! - `SetupWebviewMessageListenerImpl(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: listens for `webview-message` on the window and
//!   forwards `{handle, message}` to Cocoon as `webview.message`; non-JSON
//!   payloads are wrapped as a JSON string.
//! - `RemoveWebviewMessageListenerImpl(<Environment>, <Handle>)`: logs only.
//! - Refuses a missing window with `Ok(false)` (post) or a skipped listener; an
//!   emit failure with `Error_Common::Enum::IPCError` (mechanism: `map_err`); a
//!   notify failure is logged (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not store or actually unlisten; `RemoveWebviewMessageListenerImpl`
//!   relies on window destruction to drop listeners.
//! - Does not await notification delivery; each event spawns a task.
//! - The `WebviewMessage` envelope here duplicates `WebviewMessage::Struct`,
//!   and `WebviewMessageContext` duplicates the private struct in
//!   `WebviewProvider.rs`.

use std::collections::HashMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tauri::{Emitter, Listener, Manager};

use uuid::Uuid;

use super::super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;

/// Webview message envelope with identifier, type tag, payload, and source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebviewMessage {

	/// Unique identifier for this message.
	pub MessageIdentifier:String,

	/// Type tag for message routing and dispatch.
	pub MessageType:String,

	/// JSON payload content.
	pub Payload:Value,

	/// Optional source identifier (e.g. `host`).
	pub Source:Option<String>,
}

/// Webview message handler context
struct WebviewMessageContext {

	/// Webview window handle.
	Handle:String,

	/// Sidecar that owns the extension host.
	SideCarIdentifier:Option<String>,

	/// Pending response senders keyed by message identifier.
	PendingResponses:HashMap<String, tokio::sync::oneshot::Sender<Value>>,
}

/// Messaging operations implementation for MountainEnvironment. Emits the
/// `webview.postMessage` OTLP span.
pub(super) async fn PostMessageToWebviewImpl(
	env:&MountainEnvironment,

	handle:String,

	message:Value,
) -> Result<bool, Error_Common::Enum> {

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

/// Emits the message on the window, or reports `false` when absent.
async fn PostMessageToWebviewInner(
	env:&MountainEnvironment,

	handle:String,

	message:Value,
) -> Result<bool, Error_Common::Enum> {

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
					Error_Common::Enum::IPCError {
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
) -> Result<(), Error_Common::Enum> {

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
					match crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),

						"webview.message".to_string(),

						serde_json::json!({
							"handle": H2,
							"message": Parsed,
						}),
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
