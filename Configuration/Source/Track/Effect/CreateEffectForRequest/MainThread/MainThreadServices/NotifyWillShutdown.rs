//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::NotifyWillShutdown: will-shutdown notifier

/// Sends `ExtHostPower$onWillShutdown()` to the extension host. Called from
/// Mountain's graceful-shutdown path (`Entry::Run`).
pub async fn Fn() {

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostPower$onWillShutdown".to_string(),

		json!([]),
	)
	.await;
}

use serde_json::json;
