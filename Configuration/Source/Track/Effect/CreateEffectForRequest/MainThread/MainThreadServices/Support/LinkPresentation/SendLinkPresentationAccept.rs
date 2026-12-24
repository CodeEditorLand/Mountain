//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::LinkPresentation::SendLinkPresentationAccept: accept presentation notification

use serde_json::{Value, json};

/// Sends `ExtHostDataChannels$acceptLinkPresentation` for one watcher.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,

	Data:Value,
) -> Result<(), String> {
	let _ = Environment;

	crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostDataChannels$acceptLinkPresentation".to_string(),
		json!([Handle, Data]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}
