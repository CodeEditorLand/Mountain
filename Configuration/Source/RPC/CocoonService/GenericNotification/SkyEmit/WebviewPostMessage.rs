//! # SkyEmit::WebviewPostMessage: post into a webview panel
//!
//! ## What this is
//!
//! Emits `sky://webview/message` carrying the panel id and the payload, so the
//! renderer delivers it to the panel's page.
//!
//! ## What it refuses
//!
//! - A dropped message: the fields default and the event still fires, so the
//!   renderer is told a message arrived even when the payload is empty.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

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
