//! # SkyEmit::Webview::OnDidReceiveMessage: relay a message a webview sent back
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/post-message` to
//!   `main` with `{ handle, message, buffers }`.
//! - `MUST` relay a `bytesMessage` as a base64 entry in `buffers` with
//!   `message: null` when `stringMessage` is absent (mechanism:
//!   `match`/`STANDARD.encode`).
//! - A missing `stringMessage` and `bytesMessage` yields `message: null` and an
//!   empty `buffers` list (mechanism: `Default`).
//!
//! ## Limits
//!
//! - A `bytesMessage` that is neither a base64 string nor a JSON number array
//!   is dropped (no buffer entry); the sender must encode the bytes.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Relay a webview message as a `sky://webview/post-message` event.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0));

	let Message = match Params.get("stringMessage").and_then(Value::as_str) {
		Some(Text) => Value::String(Text.to_string()),

		None => Value::Null,
	};

	let Buffers = match Params.get("bytesMessage") {
		Some(Value::String(Text)) => json!([Text]),

		Some(Value::Array(Items)) => {
			let Bytes:Vec<u8> = Items
				.iter()
				.filter_map(|Item| {
					Item.as_u64().filter(|N| *N <= 255).map(|N| N as u8)
				})
				.collect();

			json!([STANDARD.encode(Bytes)])
		},

		_ => json!([]),
	};

	M!(Environment.ApplicationHandle.emit_to(
		"main",

		SkyEvent::Enum::WebviewPostMessage.AsStr(),

		json!({ "buffers": Buffers, "handle": Handle, "message": Message }),
	) |> Best_Effort(|Error| crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			SkyEvent::Enum::WebviewPostMessage.AsStr(),

			Error
		)));
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::{Value, json};

use tauri::Emitter;

use Common::IPC::SkyEvent;

use crate::Environment::MountainEnvironment::MountainEnvironment;
