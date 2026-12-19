//! # SkyEmit::WebviewPostMessage: post into a webview panel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/message` to `main`
//!   with `{ method, panelId, params }`.
//! - `MUST` default missing `panelId` or `method` to `""` and missing `params`
//!   to `null` (mechanism: `Or`/`Null`).
//!
//! ## Limits
//!
//! - Does not deliver the message to the panel itself.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Post a method call into a webview panel via `sky://webview/message`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = M!(Params |> Key("panelId") |> Texted |> Or("") |> Genic);

	let Method = M!(Params |> Key("method") |> Texted |> Or("") |> Genic);

	let MsgParams = M!(Params |> Key("params") |> Clone |> Null);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/message",
		json!({ "method": Method, "panelId": PanelID, "params": MsgParams }),
	);
}
