//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::TryInsertSnippet: snippet insertion effect
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationRunTime>, &Value) -> Result<Value, String>`: expands
//!   `snippet` and emits `sky://editor/apply-text-edits` for `ranges` (or the
//!   editor's stored selections when `ranges` is empty). Returns whether Sky
//!   accepted the edit.
//!
//! ## Limits
//!
//! - Refuses an empty editor id, an unresolvable editor URI or an empty range
//!   set by returning `false` without emitting.
//! - A failed emit is logged and reported as `false`; it is not an `Err`.

/// Expands `snippet` and emits `sky://editor/apply-text-edits` for `ranges`
/// (or the editor's stored selections when `ranges` is empty). Returns
/// whether Sky accepted the edit.
pub fn Fn(
	RunTime: &std::sync::Arc<ApplicationRunTime>,

	Parameters: &Value,
) -> Result<Value, String> {
	let State =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Editors;

	let ID = super::Arguments::KeyAt::Fn(Parameters, 0);

	let Snippet = match super::Arguments::ArgAt::Fn(Parameters, 2, "snippet") {
		Value::String(Text) => Text,

		_ => String::new(),
	};

	let Options = super::Arguments::ArgAt::Fn(Parameters, 4, "options");

	let RawRanges = super::Arguments::ArgAt::Fn(Parameters, 3, "ranges");

	let mut Ranges: Vec<Value> = RawRanges
		.as_array()
		.map(|Items| {
			Items
				.iter()
				.filter_map(super::Snippet::SnippetRangeOf::Fn)
				.collect::<Vec<Value>>()
		})
		.unwrap_or_default();

	if Ranges.is_empty() {
		if let Some(Selections) = State
			.TextEditors
			.Get(&ID)
			.and_then(|Editor| Editor.get("selections").cloned())
		{
			Ranges = Selections
				.as_array()
				.map(|Items| {
					Items
						.iter()
						.filter_map(super::Snippet::SnippetRangeOf::Fn)
						.collect::<Vec<Value>>()
				})
				.unwrap_or_default();
		}
	}

	let URI = super::Arguments::ResolveEditorURI::Fn(RunTime, &ID);

	if ID.is_empty() || URI.is_empty() || Ranges.is_empty() {
		return Ok(json!(false));
	}

	let Context =
		super::SnippetContext::MainThreadEditorsSnippetContext::FromURI(&URI);

	let Expanded = super::Snippet::ExpandSnippet::Fn(&Snippet, &Context);

	let Edits: Vec<Value> = Ranges
		.iter()
		.map(|Range| {
			json!({
				"forceMoveMarkers": true,
				"range": Range,
				"text": Expanded,
			})
		})
		.collect();

	let Change = move |Record: &mut serde_json::Map<String, Value>| {
		Record.insert(
			"lastSnippet".to_string(),
			json!({
				"expanded": Expanded,
				"options": Options,
				"ranges": Ranges,
				"snippet": Snippet,
			}),
		);
	};

	crate::MainThreadWriteSync!(State.TextEditors, UpdateEntry(&ID, Change));

	match RunTime.Environment.ApplicationHandle.emit_to(
		"main",
		"sky://editor/apply-text-edits",
		json!({ "edits": Edits, "uri": URI }),
	) {
		Ok(()) => Ok(json!(true)),

		Err(Error) => {
			dev_log!("ipc", "warn: [tryInsertSnippet] emit failed: {}", Error);

			Ok(json!(false))
		},
	}
}

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
