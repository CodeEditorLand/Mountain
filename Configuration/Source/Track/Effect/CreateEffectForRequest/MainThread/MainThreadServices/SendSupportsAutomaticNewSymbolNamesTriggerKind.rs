//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::SendSupportsAutomaticNewSymbolNamesTriggerKind: automatic new-symbol-names trigger support sender

/// Sends `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`
/// for one new-symbol-names provider handle and returns the ext host's answer.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,
) -> Result<Value, String> {

	let _ = Environment;

	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",

		"ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind"
			.to_string(),

		json!([Handle]),

		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

use serde_json::{Value, json};
