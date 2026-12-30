//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport::NotifyExtHost: ext-host notebook notification sender

/// Sends one notebook acceptance notification to the extension host.
///
/// Public so `NotebookProvider::OpenNotebookDocument` can announce
/// `addedDocuments`; `CloseNotebook` and `SaveNotebook` also notify through
/// this sender.
pub async fn Fn(Method:&str, Parameters:Value) {
	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&(Method.to_string()),

			Parameters,
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			Method.to_string(),
			Parameters,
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
