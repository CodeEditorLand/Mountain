//! # LibraryMountain::Environment::WebviewProvider::Messaging: webview message passing
//!
//! ## Contract
//!
//! - `PostMessageToWebviewImpl(<Environment>, <Handle>, <Message>) ->
//!   Result<bool, Error_Common::Enum>`: normalizes `Message` (a
//!   `{ message, buffers | transfer | arrayBuffers }` wrapper is split into
//!   the inner message and its buffer list; a raw byte array becomes a base64
//!   buffer) and emits the `WebviewMessage` envelope plus the canonical
//!   `{ handle, message, buffers }` fields on `WebviewPostMessage`; returns
//!   `true` when sent and `false` when the window is missing.
//! - `SetupWebviewMessageListenerImpl(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: listens for `webview-message` on the window and
//!   forwards `{handle, message, buffers}` to Cocoon as `webview.message`;
//!   non-JSON payloads are wrapped as a JSON string. A `{ message, buffers |
//!   transfer | arrayBuffers }` payload is split so Cocoon receives the
//!   message and its base64 buffers separately; an absent buffer list stays
//!   `[]`.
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
//! - Buffers are forwarded as received (base64 strings, byte arrays or
//!   `{ buffer }` wrappers); the sender does not validate that they decode.
//!   The external WebviewHost window receives the event on its own Tauri
//!   listener; Sky's main-window listener is the consumer when the handle is
//!   the main window.

use std::collections::HashMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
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

/// Splits a legacy `{ message, buffers | transfer | arrayBuffers }` wrapper
/// into the inner message and its buffer list so Sky's webview bridge can
/// revive binary payloads. A raw byte array is base64-encoded into a
/// one-element buffer list. The emitted JSON keeps the `WebviewMessage`
/// envelope fields and adds the canonical `{ handle, message, buffers }` keys
/// the Sky handler reads.
fn SplitWebviewMessage(Message:Value) -> (Value, Value) {
	if let Value::Object(Object) = &Message {
		if Object.contains_key("message") {
			let Buffers = Object
				.get("buffers")
				.or_else(|| Object.get("transfer"))
				.or_else(|| Object.get("arrayBuffers"))
				.cloned();

			if let Some(Buffers) = Buffers {
				return (
					Object.get("message").cloned().unwrap_or(Value::Null),
					Buffers,
				);
			}
		}
	}

	if let Value::Array(Items) = &Message {
		let IsByteArray = !Items.is_empty()
			&& Items
				.iter()
				.all(|Item| Item.as_u64().map(|N| N <= 255).unwrap_or(false));

		if IsByteArray {
			let Bytes:Vec<u8> = Items
				.iter()
				.filter_map(|Item| Item.as_u64().map(|N| N as u8))
				.collect();

			return (Value::Null, serde_json::json!([STANDARD.encode(Bytes)]));
		}
	}

	(Message, Value::Array(Vec::new()))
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
			let (MessageValue, Buffers) = SplitWebviewMessage(message);

			let webview_message = WebviewMessage {
				MessageIdentifier:Uuid::new_v4().to_string(),

				MessageType:"request".to_string(),

				Payload:MessageValue.clone(),

				Source:Some("host".to_string()),
			};

			let mut Payload = serde_json::to_value(&webview_message)
				.unwrap_or_else(|_| serde_json::json!({}));

			if let Some(Object) = Payload.as_object_mut() {
				Object.insert("buffers".to_string(), Buffers);

				Object.insert(
					"handle".to_string(),
					serde_json::json!(handle.clone()),
				);

				Object.insert("message".to_string(), MessageValue);
			}

			webview_window
				.emit::<Value>(
					SkyEvent::Enum::WebviewPostMessage.AsStr(),
					Payload,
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

			let Now = super::Runtime::NowMilliseconds();

			let _ = env
				.ApplicationState
				.Feature
				.Webviews
				.UpdateRuntime(&handle, |State| {
					State.Performance.MessagesPosted =
						State.Performance.MessagesPosted.saturating_add(1);

					State.Performance.LastActivityAtMs = Now;
				});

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

			let Webviews = env.ApplicationState.Feature.Webviews.clone();

			WebviewWin.listen("webview-message", move |Event| {
				let H2 = H.clone();

				let Now = super::Runtime::NowMilliseconds();

				let _ = Webviews.UpdateRuntime(&H2, |State| {
					State.Performance.MessagesReceived =
						State.Performance.MessagesReceived.saturating_add(1);

					if State.Performance.FirstMessageAtMs == 0 {
						State.Performance.FirstMessageAtMs = Now;
					}

					State.Performance.LastActivityAtMs = Now;
				});

				let RawPayload = Event.payload();

				let Parsed:Value = serde_json::from_str(RawPayload)
					.unwrap_or_else(|_| {
						// If it's not valid JSON, wrap as a string value so
						// Cocoon still receives something meaningful.
						Value::String(RawPayload.to_string())
					});

				// Webview → extension binary payloads carry base64 `buffers`
				// (or `transfer`/`arrayBuffers`) beside the message. Split
				// them so Cocoon's `webview.message` handler can rebuild real
				// `VSBuffer` entries; a payload without buffers stays `[]`.
				let (Message, Buffers) = match Parsed.as_object() {
					Some(Object)
						if Object.contains_key("message")
							&& (Object.contains_key("buffers")
								|| Object.contains_key("transfer")
								|| Object.contains_key("arrayBuffers")) =>
					{
						let Buffers = Object
							.get("buffers")
							.or_else(|| Object.get("transfer"))
							.or_else(|| Object.get("arrayBuffers"))
							.cloned()
							.unwrap_or_else(|| Value::Array(Vec::new()));

						(
							Object
								.get("message")
								.cloned()
								.unwrap_or(Value::Null),
							Buffers,
						)
					},

					_ => (Parsed.clone(), Value::Array(Vec::new())),
				};

				tokio::spawn(async move {
					match crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"webview.message".to_string(),
						serde_json::json!({
							"buffers": Buffers,
							"handle": H2,
							"message": Message,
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
