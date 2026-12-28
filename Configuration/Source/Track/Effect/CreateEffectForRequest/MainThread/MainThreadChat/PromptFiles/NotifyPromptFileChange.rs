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

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&(Method.to_string()),

			Value::Null,
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			Method.to_string(),

			Value::Null,
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] Cocoon notification failed: {:?}",

					Error
				);
			},
		}
	}
}

use serde_json::Value;
