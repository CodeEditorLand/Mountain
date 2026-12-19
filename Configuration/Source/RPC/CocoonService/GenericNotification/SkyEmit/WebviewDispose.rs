//! # SkyEmit::WebviewDispose: tear down a webview panel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://webview/dispose` to `main`
//!   with `{ panelId }`.
//! - `MUST` default a missing `panelId` to `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - Does not dispose the webview itself; the renderer owns the panel.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Tear down a webview panel by emitting `sky://webview/dispose`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = M!(Params |> Key("panelId") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/dispose",
		json!({ "panelId": PanelID }),
	);
}
