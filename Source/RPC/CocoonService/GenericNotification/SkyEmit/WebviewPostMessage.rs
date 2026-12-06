use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = Params
		.get("panelId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Method =
		Params.get("method").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let MsgParams = Params.get("params").cloned().unwrap_or(Value::Null);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/message",
		json!({ "panelId": PanelID, "method": Method, "params": MsgParams }),
	);
}
