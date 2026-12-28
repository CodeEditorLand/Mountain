//! # SkyEmit::Webview::WebviewPostMessage: post into a webview panel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/message` to `main`
//!   with `{ method, panelID, params }` and the canonical
//!   `sky://webview/post-message` with `{ handle, message, buffers }` so Sky's
//!   webview bridge revives the base64 buffers and posts into the iframe.
//! - `MUST` default missing `panelID` or `method` to `""` and missing `params`
//!   to `null` (mechanism: `Or`/`Null`).
//! - `MUST` read the handle from `panelID` or `handle` and the message from
//!   `params` or `message` so both producer shapes reach the iframe.
//! - `MUST` forward the `buffers`/`transfer`/`arrayBuffers` list (top-level or
//!   inside `params`) as `buffers`, defaulting to `[]` when absent.
//!
//! ## Limits
//!
//! - Does not deliver the message to the panel itself; Sky owns the iframe.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Post a method call into a webview panel via `sky://webview/message`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let PanelID = M!(Params |> Key("panelID") |> Texted |> Or("") |> Genic);

	let Handle = match PanelID.is_empty() {
		true => M!(Params |> Key("handle") |> Texted |> Or("") |> Genic),

		false => PanelID.clone(),
	};

	let Method = M!(Params |> Key("method") |> Texted |> Or("") |> Genic);

	let ParamsValue = M!(Params |> Key("params") |> Clone |> Null);

	let Message = match Params.get("message") {
		Some(Value) => Value.clone(),

		None => {
			// Legacy `params: { message, buffers | transfer | arrayBuffers }`
			// wrapper: forward the inner message so Sky does not post the
			// wrapper object into the iframe.
			let Wrapped = ParamsValue.get("message").is_some()

				&& (ParamsValue.get("buffers").is_some()
					|| ParamsValue.get("transfer").is_some()
					|| ParamsValue.get("arrayBuffers").is_some());

			match Wrapped {
				true => {
					ParamsValue.get("message").cloned().unwrap_or(Value::Null)
				},

				false => ParamsValue.clone(),
			}
		},
	};

	let Buffers = Params
		.get("buffers")
		.or_else(|| Params.get("transfer"))
		.or_else(|| Params.get("arrayBuffers"))
		.or_else(|| ParamsValue.get("buffers"))
		.or_else(|| ParamsValue.get("transfer"))
		.or_else(|| ParamsValue.get("arrayBuffers"))
		.cloned()
		.unwrap_or_else(|| Value::Array(Vec::new()));

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://webview/message",

		json!({
			"buffers": Buffers.clone(),
			"method": Method,
			"panelID": PanelID,
			"params": ParamsValue,
		}),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://webview/message",

			Error
		);
	}

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://webview/post-message",

		json!({ "buffers": Buffers, "handle": Handle, "message": Message }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://webview/post-message",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
