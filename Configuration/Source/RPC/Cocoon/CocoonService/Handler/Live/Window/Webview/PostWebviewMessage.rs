//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Webview::PostWebviewMessage: posts a webview message
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: normalises
//!   the message `oneof` to a JSON string or `null`, emits
//!   `sky://webview/post-message` with `{handle, message, buffers}` and returns
//!   `Empty`. A `bytesMessage` is emitted as `message: null` plus one base64
//!   `buffers` entry so Sky's webview bridge revives it as an ArrayBuffer.
//!
//! ## Limits
//!
//! - Does not call the `WebviewProvider` `PostMessageToWebview` trait; it only
//!   emits the event.
//! - Does not report emission failures: the result is discarded.
//! - Does not validate the handle or message size.
//! - A `stringMessage` is forwarded as the JSON string the caller sent; the
//!   base64 buffer list is empty for that variant.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits an extension-to-webview message on `sky://webview/post-message`.
pub async fn Fn(
	Service:&Struct,

	Request:PostWebviewMessageRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] post_webview_message: handle={}",

		Request.handle
	);

	let (Payload, Buffers) = match &Request.message {
		Some(post_webview_message_request::Message::StringMessage(S)) => {
			(json!(S), json!([]))
		},

		Some(post_webview_message_request::Message::BytesMessage(B)) => {
			(serde_json::Value::Null, json!([STANDARD.encode(B)]))
		},

		None => (serde_json::Value::Null, json!([])),
	};

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://webview/post-message",

		json!({ "buffers": Buffers, "handle": Request.handle, "message": Payload }),
	);

	Ok(Response::new(Empty {}))
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{
	Empty,
	PostWebviewMessageRequest,
	post_webview_message_request,
};

use crate::{RPC::CocoonService::Struct, dev_log};
