//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::SendInlineCompletionsUnificationState: inline-completions unification state sender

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

	crate::MainThreadWrite!(
		Environment
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.InlineCompletionsUnificationState,

		Insert("current".to_string(), State.clone())
	);

	crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState"
			.to_string(),

		json!([State]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

use serde_json::{Value, json};
