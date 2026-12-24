//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::NotifyToolsChanged: tool DTO change notification

use serde_json::{Value, json};

/// Notifies the ext host of the current tool DTO list.
pub(in super::super::super) async fn Fn(Tools:Vec<Value>) {
	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostLanguageModelTools$onDidChangeTools".to_string(),
		json!([Tools]),
	)
	.await;
}
