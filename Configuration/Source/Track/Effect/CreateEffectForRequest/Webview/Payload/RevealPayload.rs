//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Payload::RevealPayload: builds the `sky://webview/reveal` payload shared by `$reveal`, `reveal` and `$show`

/// Builds the `sky://webview/reveal` payload shared by `$reveal`, `reveal` and
/// `$show`.
pub fn Fn(Handle: Value, PreserveFocus: bool, ViewColumn: Value) -> Value {
	json!({
		"handle": Handle,
		"preserveFocus": PreserveFocus,
		"viewColumn": ViewColumn,
	})
}

use serde_json::{Value, json};
