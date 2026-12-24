//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::LinkPresentation::SendLinkPresentationDispose: dispose-watcher notification

use serde_json::json;

/// Sends `ExtHostDataChannels$disposeLinkPresentationWatcher`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Handle:u32,
) -> Result<(), String> {
	let _ = Environment;

	crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostDataChannels$disposeLinkPresentationWatcher".to_string(),
		json!([Handle]),
	)
	.await
	.map_err(|Error| format!("{:?}", Error))
}
