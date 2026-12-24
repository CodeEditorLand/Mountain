//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::NotifyChatModelsChanged: chat model-list change notification

/// Notifies the ext host that the chat model list may have changed.
pub(in super::super::super) async fn Fn() {
	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostChatProvider$onChatModelsChange".to_string(),
		Value::Null,
	)
	.await;
}

use serde_json::Value;
