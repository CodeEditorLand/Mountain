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

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostNotebookRenderers$postRendererMessage".to_string(),

		json!([EditorID, RendererID, Message]),
	)
	.await;

	Ok(json!(null))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
