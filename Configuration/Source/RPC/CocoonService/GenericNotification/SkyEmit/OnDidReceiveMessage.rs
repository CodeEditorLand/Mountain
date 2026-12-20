//! # SkyEmit::OnDidReceiveMessage: relay a message a webview sent back
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/post-message` to
//!   `main` with `{ handle, message }`.
//! - `MUST` relay a `bytesMessage` as the literal `[binary]` when
//!   `stringMessage` is absent (mechanism: `Or_Else`/`Map`).
//! - A missing `stringMessage` and `bytesMessage` yields an empty message
//!   (mechanism: `Default`).
//!
//! ## Limits
//!
//! - Does not deliver the binary payload; only the `[binary]` placeholder.
//! - Ignores the result of `emit_to`; a failed emit is not reported.

use serde_json::{Value, json};

use tauri::Emitter;

use Common::IPC::SkyEvent;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Relay a webview message as a `sky://webview/post-message` event.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0));

	let Message = M!(
		Params
			|> Key("stringMessage")
			|> Texted
			|> Map(|S| S.to_string())
			|> Or_Else(|| M!(Params
				|> Key("bytesMessage")
				|> Map(|_| String::from("[binary]"))))
			|> Default
	);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		SkyEvent::Enum::WebviewPostMessage.AsStr(),

		json!({ "handle": Handle, "message": Message }),
	);
}
