//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport::EmitNotebookDocumentChanged: notebook document change emit

/// Emits one notebook document change batch (`rawEvents`) so Sky can forward
/// `ExtHostNotebookDocuments$acceptModelChanged`. The wire channel is a
/// literal wire name matching the generated
/// `SkyEvent::NotebookDocumentChanged` variant.
pub(in super::super) fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	Document:&Value,

	RawEvents:Vec<Value>,
) {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&run_time.Environment.ApplicationHandle,

		"sky://notebook/document-changed",

		json!({
			"dirty": Document
				.get("dirty")
				.and_then(Value::as_bool)
				.unwrap_or(true),
			"metadata": Document
				.get("metadata")
				.cloned()
				.unwrap_or_else(|| json!({})),
			"rawEvents": RawEvents,
			"uri": Document
				.get("uri")
				.cloned()
				.unwrap_or_else(|| json!(Key)),
			"versionId": Document
				.get("version")
				.cloned()
				.unwrap_or_else(|| json!(1)),
		}),
	);
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Emitter;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
