//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::SendSetWordDefinitions: word-definitions sender

/// Sends `ExtHostLanguageFeatures$setWordDefinitions` and stores the last
/// accepted list under `WordDefinitions`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Definitions:Value,
) -> Result<(), String> {

	crate::MainThreadWrite!(
		Environment
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.WordDefinitions,

		Insert("current".to_string(), Definitions.clone())
	);

	crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostLanguageFeatures$setWordDefinitions".to_string(),

		json!([Definitions]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

use serde_json::{Value, json};
