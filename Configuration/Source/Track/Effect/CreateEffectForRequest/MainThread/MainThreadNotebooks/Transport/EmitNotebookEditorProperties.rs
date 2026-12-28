//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Transport::EmitNotebookEditorProperties: notebook editor properties emit

/// Emits one notebook editor's properties so Sky can forward
/// `ExtHostNotebookEditors$acceptEditorPropertiesChanged` (selections and
/// visible ranges) and `$acceptEditorViewColumns` (view column). The wire
/// channel is a literal wire name matching the generated
/// `SkyEvent::NotebookEditorPropertiesChanged` variant.
pub(in super::super) fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	EditorID:&str,

	URI:&Value,

	ViewType:&str,

	Editor:&Value,
) {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&run_time.Environment.ApplicationHandle,

		"sky://notebook/editor-properties-changed",

		json!({
			"editorId": EditorID,
			"options": Editor
				.get("options")
				.cloned()
				.unwrap_or_else(|| json!({})),
			"selections": Editor
				.get("selections")
				.cloned()
				.unwrap_or_else(|| json!([])),
			"uri": URI,
			"viewColumn": Editor
				.get("viewColumn")
				.cloned()
				.unwrap_or(Value::Null),
			"viewType": ViewType,
			"visibleRanges": Editor
				.get("visibleRanges")
				.cloned()
				.unwrap_or_else(|| json!([])),
		}),
	);
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Emitter;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
