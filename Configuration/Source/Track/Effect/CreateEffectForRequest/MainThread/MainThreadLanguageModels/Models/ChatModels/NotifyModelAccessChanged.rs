//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::NotifyModelAccessChanged: model access-list notification

use serde_json::{Value, json};

/// Notifies the ext host of model access-list entries.
pub(in super::super::super) async fn Fn(Entries:Vec<Value>) {
	if Entries.is_empty() {
		return;
	}

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostChatProvider$updateModelAccesslist".to_string(),
		json!([Entries]),
	)
	.await;
}
