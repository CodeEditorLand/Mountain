//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Payload::PanelCreatePayload: builds the `sky://webview/create` payload shared by the positional create arms

/// Builds the `sky://webview/create` payload shared by the positional
/// `$webview:create` and `$createWebviewPanel` arms.
pub fn Fn(
	Extension: Value,

	Handle: Value,

	ViewType: String,

	InitData: &Value,

	ShowOptions: &Value,

	ExtraOptions: Option<&Value>,
) -> Value {
	let Title = match InitData.get("title") {
		Some(Value::String(Text)) => Text.clone(),

		_ => ViewType.clone(),
	};

	json!({
		"extension": Extension,
		"handle": Handle,
		"iconPath": InitData.get("iconPath").cloned().unwrap_or(Value::Null),
		"options": Value::Object(super::PanelOptionsOf::Fn(InitData, ExtraOptions)),
		"preserveFocus": ShowOptions
			.get("preserveFocus")
			.and_then(Value::as_bool)
			.unwrap_or(false),
		"title": Title,
		"viewColumn": ShowOptions
			.get("viewColumn")
			.cloned()
			.unwrap_or(Value::Null),
		"viewType": ViewType,
	})
}

use serde_json::{Value, json};
