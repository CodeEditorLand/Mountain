//! # SkyEmit::WebviewPostMessage: post into a webview panel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/message` to `main`
//!   with `{ method, panelId, params }` and the canonical
//!   `sky://webview/post-message` with `{ handle, message }` so Sky's webview
//!   bridge posts into the iframe.
//! - `MUST` default missing `panelId` or `method` to `""` and missing `params`
//!   to `null` (mechanism: `Or`/`Null`).
//! - `MUST` read the handle from `panelId` or `handle` and the message from
//!   `params` or `message` so both producer shapes reach the iframe.
//!
//! ## Limits
//!
//! - Does not deliver the message to the panel itself; Sky owns the iframe.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Post a method call into a webview panel via `sky://webview/message`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let PanelID = M!(Params |> Key("panelId") |> Texted |> Or("") |> Genic);

	let Handle = match PanelID.is_empty() {
		true => M!(Params |> Key("handle") |> Texted |> Or("") |> Genic),

		false => PanelID.clone(),
	};

	let Method = M!(Params |> Key("method") |> Texted |> Or("") |> Genic);

	let ParamsValue = M!(Params |> Key("params") |> Clone |> Null);

	let Message = match Params.get("message") {
		Some(Value) => Value.clone(),

		None => ParamsValue.clone(),
	};

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://webview/message",

		json!({ "method": Method, "panelId": PanelID, "params": ParamsValue }),
	);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://webview/post-message",

		json!({ "handle": Handle, "message": Message }),
	);
}
