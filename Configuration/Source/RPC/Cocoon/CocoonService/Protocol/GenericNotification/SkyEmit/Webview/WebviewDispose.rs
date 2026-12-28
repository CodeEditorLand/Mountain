//! # SkyEmit::Webview::WebviewDispose: tear down a webview panel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/dispose` to `main`
//!   with `{ handle, panelID }`.
//! - `MUST` default a missing `panelID` to `""` (mechanism: `Or`) and mirror it
//!   into `handle` so Sky's `panelID ?? handle` lookup always finds it.
//!
//! ## Limits
//!
//! - Does not dispose the webview itself; the renderer owns the panel.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Tear down a webview panel by emitting `sky://webview/dispose`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let PanelID = M!(Params |> Key("panelID") |> Texted |> Or("") |> Genic);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://webview/dispose",

		json!({ "handle": PanelID, "panelID": PanelID }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://webview/dispose",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
