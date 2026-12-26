//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::LinkPresentation::SendLinkPresentationCreateWatcher: create-watcher request

/// Sends `ExtHostDataChannels$createLinkPresentationWatcher` and returns the
/// provider's initial presentation.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,

	ProviderHandle:u32,

	Resource:Value,
) -> Result<Value, String> {

	let _ = Environment;

	crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",

		"ExtHostDataChannels$createLinkPresentationWatcher".to_string(),

		json!([Handle, ProviderHandle, Resource]),

		5000,
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}

use serde_json::{Value, json};
