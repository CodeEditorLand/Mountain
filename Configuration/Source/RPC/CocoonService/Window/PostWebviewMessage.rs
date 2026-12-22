//! # LibraryMountain::RPC::CocoonService::Window::PostWebviewMessage: posts a webview message
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: normalises
//!   the message `oneof` to a JSON string, byte array or `null`, emits
//!   `sky://webview/post-message` with `{handle, message}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not call the `WebviewProvider` `PostMessageToWebview` trait; it only
//!   emits the event.
//! - Does not report emission failures: the result is discarded.
//! - Does not validate the handle or message size.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{
	Empty,
	PostWebviewMessageRequest,
	post_webview_message_request,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits an extension-to-webview message on `sky://webview/post-message`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:PostWebviewMessageRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] post_webview_message: handle={}",

		Request.handle
	);

	let Payload = match &Request.message {
		Some(post_webview_message_request::Message::StringMessage(S)) => {
			json!(S)
		},

		Some(post_webview_message_request::Message::BytesMessage(B)) => {
			json!(B)
		},

		None => serde_json::Value::Null,
	};

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://webview/post-message",

		json!({ "handle": Request.handle, "message": Payload }),
	);

	Ok(Response::new(Empty {}))
}
