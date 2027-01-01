//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::SaveNotebook: notebook save effect

/// Serializes the stored notebook document through its matching serializer
/// (`ExtHostNotebook$notebookToData`) and sends the real bytes to Sky's
/// `sky://workspace/save` request; marks the document saved and mirrors the
/// dirty/saved transition to the ext host only after Sky acknowledges.
pub async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	URI:&Value,
) -> Result<bool, String> {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Key = KeyText(URI);

	if Key.is_empty() {
		return Ok(false);
	}

	if State.Documents.Get(&Key).is_none() {
		return Ok(false);
	}

	// Give extensions their `onWillSaveNotebookDocument` window before the
	// document is serialized, bounded so a hung extension host cannot block
	// the save. Cocoon's `document.willSave` route sends `notebook: true`
	// payloads to the upstream `ExtHostNotebookDocumentSaveParticipant`.
	match tokio::time::timeout(
		std::time::Duration::from_millis(1500),

		Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"document.willSave".to_string(),

			json!({ "notebook": true, "reason": 1, "uri": URI }),
		),
	)
	.await
	{
		Err(_) => {
			dev_log!(
				"ipc",

				"warn: [trySaveNotebook] document.willSave timed out after 1500 ms"
			);
		},

		Ok(Err(Error)) => {
			dev_log!(
				"ipc",

				"warn: [trySaveNotebook] document.willSave failed: {}",

				Error
			);
		},

		Ok(Ok(())) => {},
	}

	// Listeners may have applied edits through `$tryApplyWorkspaceEdit`; read
	// the document again so the serializer sees the post-willSave state.
	let Some(Document) = State.Documents.Get(&Key) else {
		return Ok(false);
	};

	let ViewType = Document
		.get("viewType")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Version = Document.get("version").and_then(Value::as_u64).unwrap_or(0);

	let Serialized = if let Some((Handle, _)) =
		super::super::Serializer::SerializerFor::Fn(State, &ViewType, &Key)

	{
		let Cells:Vec<Value> = Document
			.get("cells")
			.and_then(Value::as_array)
			.map(|Cells| {
				Cells
					.iter()
					.map(super::super::Serializer::SerializerCellOf::Fn)
					.collect()
			})
			.unwrap_or_default();

		ReverseRequest(
			run_time,

			"ExtHostNotebook$notebookToData",

			json!([
				HandleValue(&Handle),

				json!({
					"cells": Cells,
					"metadata": Document
						.get("metadata")
						.cloned()
						.unwrap_or_else(|| json!({})),
				})
			]),

			15000,
		)
		.await
		.ok()
		.and_then(|Answer| super::super::Serializer::Base64Of::Fn(&Answer))
	} else {
		None
	};

	let Payload = match &Serialized {
		Some(Bytes) => {
			json!({
				"bytes": Bytes,
				"dirty": false,
				"uri": URI,
				"versionId": Version,
				"viewType": ViewType,
			})
		},

		None => URI.clone(),
	};

	if let Err(Error) =
		crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
			&run_time.Environment,

			"sky://workspace/save",

			Payload,
		)
		.await
	{
		dev_log!(
			"ipc",

			"warn: [trySaveNotebook] Sky did not answer ({:?}); returning false",

			Error
		);

		return Ok(false);
	}

	crate::MainThreadWrite!(
		State.Documents,

		UpdateEntry(&Key, move |Document| {
			Document.insert("dirty".to_string(), json!(false));

			Document.insert("state".to_string(), json!("saved"));

			let Version =
				Document.get("version").and_then(Value::as_u64).unwrap_or(0)

					+ 1;

			Document.insert("version".to_string(), json!(Version));

			Document.insert("savedAt".to_string(), json!(NowMillis()));

			Document
				.insert("serialized".to_string(), json!(Serialized.is_some()));
		})
	);

	super::super::Transport::NotifyExtHost::Fn(
		"ExtHostNotebookDocuments$acceptDirtyStateChanged",

		json!([URI, false]),
	)
	.await;

	super::super::Transport::NotifyExtHost::Fn(
		"ExtHostNotebookDocuments$acceptModelSaved",

		json!([URI]),
	)
	.await;

	Ok(true)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	KeyText::Fn as KeyText,
	NowMillis::Fn as NowMillis,
	ReverseRequest::Fn as ReverseRequest,
};
