//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::SendInlineCompletionsUnificationState: inline-completions unification state sender

use serde_json::{Value, json};

/// Sends `ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState` and
/// stores the last accepted state under `InlineCompletionsUnificationState`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	State:Value,
) -> Result<(), String> {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.InlineCompletionsUnificationState
		.Insert("current".to_string(), State.clone());

	crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState"
			.to_string(),
		json!([State]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}
