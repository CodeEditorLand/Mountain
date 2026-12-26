//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport::NotifyExtHost: ext-host notebook notification sender

/// Sends one notebook acceptance notification to the extension host.
pub(in super::super) async fn Fn(Method:&str, Parameters:Value) {

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		Method.to_string(),

		Parameters,
	)
	.await;
}

use serde_json::Value;
