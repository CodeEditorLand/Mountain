//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PostRendererMessage: renderer message forwarder

/// Sends one renderer-to-extension message through
/// `ExtHostNotebookRenderers$postRendererMessage(editorId, rendererId,
/// message)`.
pub async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	EditorID:&str,

	RendererID:&str,

	Message:Value,
) -> Result<Value, String> {

	let _ = run_time;

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&("ExtHostNotebookRenderers$postRendererMessage".to_string()),

			json!([EditorID, RendererID, Message]),
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostNotebookRenderers$postRendererMessage".to_string(),

			json!([EditorID, RendererID, Message]),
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

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Effect:MainThreadNotebooks:PostRendererMessage",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
