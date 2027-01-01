//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::CloseNotebook: close-notebook effect

/// Close-notebook effect: evicts the document, its editors, its cell and
/// notebook executions, tells the ext host (`removedDocuments`/
/// `removedEditors`) and emits `sky://notebook/closed`.
///
/// This is not a MainThread wire method (the ext host protocol has no
/// notebook-close call): Sky's `sky:notebook:closed` IPC arm invokes it
/// directly, which is why it is a standalone function rather than a
/// `Matches::Fn`/`CreateEffect::Fn` arm.
pub async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Parameters:Value,
) -> Result<Value, String> {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let URI = Parameters
		.get(0)
		.and_then(|Item| Item.get("uri"))
		.cloned()
		.or_else(|| Parameters.get("uri").cloned())
		.unwrap_or_else(|| ValueAt(&Parameters, 0));

	let Key = KeyText(&URI);

	if !Key.is_empty() {
		let RemovedURI = match &URI {
			Value::String(Text) => {
				super::super::Cell::URIComponentsOfText::Fn(Text)
			},

			_ => URI.clone(),
		};

		let RemovedEditors:Vec<String> = State
			.Editors
			.Keys()
			.into_iter()
			.filter(|EditorID| {
				State
					.Editors
					.Get(EditorID)
					.map(|Editor| {
						let EditorURI =
							Editor.get("uri").unwrap_or(&Value::Null);

						KeyText(EditorURI) == Key
							|| EditorURI.as_str() == Some(Key.as_str())
					})
					.unwrap_or(false)
			})
			.collect();

		for EditorID in &RemovedEditors {
			crate::MainThreadWrite!(State.Editors, Remove(EditorID));
		}

		let RemainingVisible:Vec<String> = State
			.Editors
			.Keys()
			.into_iter()
			.filter(|EditorID| {
				State
					.Editors
					.Get(EditorID)
					.and_then(|Editor| {
						Editor.get("visible").and_then(Value::as_bool)
					})
					.unwrap_or(false)
			})
			.collect();

		crate::MainThreadWrite!(
			// Evict the closed document and every execution bound to it; the
			// ext host and Sky are told about the close.
			State.Documents,

			Remove(&Key)
		);

		for ExecutionKey in State.Executions.Keys() {
			if State
				.Executions
				.Get(&ExecutionKey)
				.map(|Execution| {
					KeyText(Execution.get("uri").unwrap_or(&Value::Null)) == Key
				})
				.unwrap_or(false)

			{
				crate::MainThreadWrite!(
					State.Executions,

					Remove(&ExecutionKey)
				);
			}
		}

		for ExecutionKey in State.NotebookExecutions.Keys() {
			if State
				.NotebookExecutions
				.Get(&ExecutionKey)
				.map(|Execution| {
					KeyText(Execution.get("uri").unwrap_or(&Value::Null)) == Key
				})
				.unwrap_or(false)

			{
				crate::MainThreadWrite!(
					State.NotebookExecutions,

					Remove(&ExecutionKey)
				);
			}
		}

		super::super::Transport::NotifyExtHost::Fn(
			"ExtHostNotebook$acceptDocumentAndEditorsDelta",

			json!({
				"value": {
					"newActiveEditor": Value::Null,
					"removedDocuments": [RemovedURI],
					"removedEditors": RemovedEditors,
					"visibleEditors": RemainingVisible,
				},
			}),
		)
		.await;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&run_time.Environment.ApplicationHandle,

			SkyEvent::Enum::NotebookClosed.AsStr(),

			json!({ "uri": URI }),
		);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Effect:MainThreadNotebooks:CloseNotebook",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Emitter;

use Common::IPC::SkyEvent;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::super::Utilities::{
	KeyText::Fn as KeyText,
	ValueAt::Fn as ValueAt,
};
