//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles::NotifyPromptFileChange: ext-host prompt-file change notification

/// Sends the ext-host change notification for one prompt-file type so the
/// `ExtHostChatAgents2` cached `provide*` promise is cleared and the
/// extension-facing `onDidChange*` event fires.
pub(in super::super) async fn Fn(Type:&str) {

	let Method = match Type {
		"agent" => "ExtHostChatAgents2$onDidChangeCustomAgents",

		"instructions" => "ExtHostChatAgents2$onDidChangeInstructions",

		"skill" => "ExtHostChatAgents2$onDidChangeSkills",

		"hook" => "ExtHostChatAgents2$onDidChangeHooks",

		_ => return,
	};

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		Method.to_string(),

		Value::Null,
	)
	.await;
}

use serde_json::Value;
