//! Notification handlers that forward events to Sky via `app.emit()`.
//! Covers: webview messages, status bar, output channels, progress,
//! `openExternal`, and language configuration.
use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

// ── Webview ───────────────────────────────────────────────────────────────
pub fn HandleOnDidReceiveMessage(
	Params:Value,

	Environment:&MountainEnvironment,
) {
	let Handle = Params.get("handle").and_then(|V| V.as_u64()).unwrap_or(0);

	let Message = Params
		.get("stringMessage")
		.and_then(|V| V.as_str())
		.map(|S| S.to_string())
		.or_else(|| Params.get("bytesMessage").map(|_| "[binary]".to_string()))
		.unwrap_or_default();

	let _ = Environment.ApplicationHandle.emit(
		"sky://webview/postMessage",
		json!({ "handle": Handle, "message": Message }),
	);
}

pub fn HandleWebviewPostMessage(
	Params:Value,

	Environment:&MountainEnvironment,
) {
	let PanelID = Params
		.get("panelId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Method =
		Params.get("method").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let MsgParams = Params.get("params").cloned().unwrap_or(Value::Null);

	let _ = Environment.ApplicationHandle.emit(
		"sky://webview/message",
		json!({ "panelId": PanelID, "method": Method, "params": MsgParams }),
	);
}

pub fn HandleWebviewDispose(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = Params
		.get("panelId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://webview/dispose", json!({ "panelId": PanelID }));
}

// ── Status bar ────────────────────────────────────────────────────────────
pub fn HandleSetStatusBarText(Params:Value, Environment:&MountainEnvironment) {
	let ItemID =
		Params.get("itemId").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Text =
		Params.get("text").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://statusbar/update", json!({ "id": ItemID, "text": Text }));
}

pub fn HandleDisposeStatusBarItem(
	Params:Value,

	Environment:&MountainEnvironment,
) {
	let ItemID =
		Params.get("itemId").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://statusbar/dispose", json!({ "id": ItemID }));
}

// ── Output channels ───────────────────────────────────────────────────────
pub fn HandleOutputCreate(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Name =
		Params.get("name").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://output/create", json!({ "id": ID, "name": Name }));
}

pub fn HandleOutputAppend(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Text =
		Params.get("value").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment.ApplicationHandle.emit(
		"sky://output/append",
		json!({ "channel": Channel, "text": Text }),
	);
}

pub fn HandleOutputAppendLine(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Line =
		Params.get("value").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment.ApplicationHandle.emit(
		"sky://output/append",
		json!({ "channel": Channel, "text": format!("{}\n", Line) }),
	);
}

pub fn HandleOutputClear(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://output/clear", json!({ "channel": Channel }));
}

pub fn HandleOutputShow(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://output/show", json!({ "channel": Channel }));
}

pub fn HandleOutputDispose(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://output/dispose", json!({ "channel": Channel }));
}

// ── Progress ──────────────────────────────────────────────────────────────
pub fn HandleProgressStart(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Title =
		Params.get("title").and_then(|V| V.as_str()).map(|S| S.to_string());

	let Location = Params.get("location").cloned();

	let Cancellable =
		Params.get("cancellable").and_then(|V| V.as_bool()).unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit(
		"sky://progress/start",

		json!({ "id": ID, "title": Title, "location": Location, "cancellable": Cancellable }),
	);
}

pub fn HandleProgressUpdate(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Message =
		Params.get("message").and_then(|V| V.as_str()).map(|S| S.to_string());

	let Increment = Params.get("increment").and_then(|V| V.as_f64());

	let _ = Environment.ApplicationHandle.emit(
		"sky://progress/update",
		json!({ "id": ID, "message": Message, "increment": Increment }),
	);
}

pub fn HandleProgressComplete(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://progress/complete", json!({ "id": ID }));
}

// ── Misc ──────────────────────────────────────────────────────────────────
pub fn HandleOpenExternal(Params:Value, Environment:&MountainEnvironment) {
	let Url =
		Params.get("url").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Url }));
}

pub fn HandleSetLanguageConfiguration(
	Params:Value,

	Environment:&MountainEnvironment,
) {
	// Emit the full params (language + configuration) so Sky's Monaco bridge
	// receives the actual rules (brackets, comments, indentation, etc.).
	let _ =
		Environment.ApplicationHandle.emit("sky://language/configure", &Params);
}
