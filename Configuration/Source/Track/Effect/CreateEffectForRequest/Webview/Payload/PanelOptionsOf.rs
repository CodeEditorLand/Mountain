//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Payload::PanelOptionsOf: panel option flattening

/// Flattens the vanilla panel init-data option groups (`panelOptions`,
/// `webviewOptions`, `options`) into the single `options` object Sky reads,
/// then overlays any explicit `Extra` options object.
pub fn Fn(
	InitData: &Value,

	Extra: Option<&Value>,
) -> serde_json::Map<String, Value> {
	let mut Options = serde_json::Map::new();

	for Key in ["panelOptions", "webviewOptions", "options"] {
		if let Some(Value::Object(Map)) = InitData.get(Key) {
			for (Name, Value) in Map {
				Options.insert(Name.clone(), Value.clone());
			}
		}
	}

	if let Some(Value::Object(Map)) = Extra {
		for (Name, Value) in Map {
			Options.insert(Name.clone(), Value.clone());
		}
	}

	Options
}

use serde_json::Value;
