//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::ProfileContent::SendReadProfile: profile read request

/// Sends `ExtHostProfileContentHandlers$readProfile` and stores the returned
/// profile content under `ProfileContent[ID]`.
///
/// # Errors
///
/// Returns the transport error text when the extension host is unavailable.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ID:&str,

	Target:Value,
) -> Result<Value, String> {

	if ID.is_empty() {
		return Err(
			"profileContent.readProfile requires a non-empty handler id"
				.to_string(),
		);
	}

	let Result = crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",

		"ExtHostProfileContentHandlers$readProfile".to_string(),

		json!([ID, Target]),

		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))?;

	crate::MainThreadWrite!(
		Environment.ApplicationState.Feature.MainThread.Services.ProfileContent,

		Insert(ID.to_string(), Result.clone())
	);

	Ok(Result)
}

use serde_json::{Value, json};
