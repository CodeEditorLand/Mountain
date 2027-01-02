//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Listener::SetupWebviewMessageListenerImpl: sets up a message listener for a specific Webview

/// Sets up a message listener for a specific Webview.
///
/// When an extension iframe calls `acquireVsCodeApi().postMessage(data)`,
/// the iframe's `pre/index.html` shim fires a `webview-message` Tauri event
/// on the webview window. We forward it to Cocoon via
/// `SendNotificationToSideCar("cocoon-main", "webview.message", {handle,
/// message})` so the extension host's `onDidReceiveMessage` subscriber fires.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	handle: String,
) -> Result<(), Error_Common::ErrorCommon> {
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

				let Now = Hosted::Time::Now_Millis::Fn();

				#[cfg(not(feature = "ReactorSurfaceState"))]
				let _ = Webviews.UpdateRuntime(&H2, |State| {
					State.Performance.MessagesReceived =
						State.Performance.MessagesReceived.saturating_add(1);

					if State.Performance.FirstMessageAtMs == 0 {
						State.Performance.FirstMessageAtMs = Now;
					}

					State.Performance.LastActivityAtMs = Now;
				});

				#[cfg(feature = "ReactorSurfaceState")]
				{
					let WebviewsForUpdate = Webviews.clone();

					let HandleForUpdate = H2.clone();

					Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let _ = WebviewsForUpdate
								.UpdateRuntime(&HandleForUpdate, move |State| {
									State.Performance.MessagesReceived = State
										.Performance
										.MessagesReceived
										.saturating_add(1);

									if State.Performance.FirstMessageAtMs == 0 {
										State.Performance.FirstMessageAtMs =
											Now;
									}

									State.Performance.LastActivityAtMs = Now;
								})
								.await;
						},
					)
					.expect("Hosted::Execution spawn requires a Tokio runtime");
				}

				let RawPayload = Event.payload();

				let Parsed: Value = serde_json::from_str(RawPayload)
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

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						match Vine::Client::Dispatch::SendNotification::Fn(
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
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");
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

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Listener, Manager};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
