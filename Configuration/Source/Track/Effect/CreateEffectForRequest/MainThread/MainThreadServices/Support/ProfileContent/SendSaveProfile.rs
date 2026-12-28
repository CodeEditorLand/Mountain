//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::ProfileContent::SendSaveProfile: profile save request

/// Sends `ExtHostProfileContentHandlers$saveProfile` and stores the saved
/// profile content under `ProfileContent[ID]`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ID:&str,

	Name:&str,

	Content:&str,
) -> Result<Value, String> {

	if ID.is_empty() {
		return Err(
			"profileContent.saveProfile requires a non-empty handler id"
				.to_string(),
		);
	}

	let Result = crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",

		"ExtHostProfileContentHandlers$saveProfile".to_string(),

		json!([ID, Name, Content]),

		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))?;

	crate::MainThreadWrite!(
		Environment.ApplicationState.Feature.MainThread.Services.ProfileContent,

		Insert(
			ID.to_string(),

			json!({ "content": Content, "name": Name, "result": Result }),
		)
	);

	Ok(Result)
}

use serde_json::{Value, json};
