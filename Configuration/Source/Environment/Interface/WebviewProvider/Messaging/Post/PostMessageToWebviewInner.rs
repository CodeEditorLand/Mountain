//! # LibraryMountain::Environment::Interface::WebviewProvider::Messaging::Post::PostMessageToWebviewInner: leaf

/// Emits the message on the window, or reports `false` when absent.
pub(crate) async fn Fn(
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

			let Now = super::super::super::Runtime::NowMilliseconds::Fn();

			#[cfg(not(feature = "ReactorSurfaceState"))]
			let _ = env.ApplicationState.Feature.Webviews.UpdateRuntime(
				&handle,

				|State| {
					State.Performance.MessagesPosted =
						State.Performance.MessagesPosted.saturating_add(1);

					State.Performance.LastActivityAtMs = Now;
				},
			);

			#[cfg(feature = "ReactorSurfaceState")]
			let _ = env
				.ApplicationState
				.Feature
				.Webviews
				.UpdateRuntime(&handle, move |State| {
					State.Performance.MessagesPosted =
						State.Performance.MessagesPosted.saturating_add(1);

					State.Performance.LastActivityAtMs = Now;
				})
				.await;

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

use std::collections::HashMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tauri::{Emitter, Listener, Manager};

use uuid::Uuid;

use super::{
	super::{
		super::super::super::super::MountainEnvironment::MountainEnvironment,
		Types::WebviewMessage::Struct as WebviewMessage,
	},
	SplitWebviewMessage::Fn as SplitWebviewMessage,
};

use crate::dev_log;
