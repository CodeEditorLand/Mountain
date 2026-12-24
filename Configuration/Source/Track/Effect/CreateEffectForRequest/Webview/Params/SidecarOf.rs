//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::SidecarOf: sidecar name

use serde_json::Value;

/// Reads the Cocoon sidecar from a named `sidecar` field, defaulting to
/// `"cocoon-main"`.
pub fn Fn(Parameters:&Value) -> String {
	Parameters
		.get("sidecar")
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| "cocoon-main".to_string())
}
