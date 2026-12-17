//! # Mountain::RPC::CocoonService::Window::PostWebviewMessage
//!
//! ## What this is
//!
//! Pushes a message from the extension into the webview via the canonical
//! kebab-case channel `sky://webview/post-message` (the camelCase
//! `sky://webview/postMessage` channel is retired); payload `oneof` becomes a
//! JSON string, byte array or `null`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{
	Empty,
	PostWebviewMessageRequest,
	post_webview_message_request,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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

	let _ = Service.environment.ApplicationHandle.emit(
		"sky://webview/post-message",
		json!({ "handle": Request.handle, "message": Payload }),
	);

	Ok(Response::new(Empty {}))
}
