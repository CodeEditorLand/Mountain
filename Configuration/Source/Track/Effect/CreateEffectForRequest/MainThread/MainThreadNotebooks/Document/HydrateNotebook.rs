//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::HydrateNotebook: notebook hydrator

/// Deserializes a newly opened notebook through the matching ext-host
/// serializer (`ExtHostNotebook$dataToNotebook`) and stores the normalized
/// cells/metadata on the document.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	URI:&Value,

	ViewType:&str,
) -> Option<Value> {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let (Handle, SerializerViewType) =
		super::super::Serializer::SerializerFor::Fn(State, ViewType, Key)?;

	let Bytes = super::ReadNotebookBytes::Fn(run_time, Key, URI).await?;

	let Answer = ReverseRequest(
		run_time,

		"ExtHostNotebook$dataToNotebook",

		json!([HandleValue(&Handle), { "buffer": B64.encode(&Bytes) }]),

		15000,
	)
	.await
	.ok()?;

	let Normalized =
		super::super::Serializer::NormalizeNotebookData::Fn(&Answer);

	let Cells = Normalized.get("cells").cloned().unwrap_or_else(|| json!([]));

	let Metadata =
		Normalized.get("metadata").cloned().unwrap_or_else(|| json!({}));

	crate::MainThreadWrite!(
		State.Documents,

		UpdateEntry(Key, move |Document| {
			Document.insert("cells".to_string(), Cells.clone());

			Document.insert("metadata".to_string(), Metadata.clone());

			if !SerializerViewType.is_empty() {
				Document
					.insert("viewType".to_string(), json!(SerializerViewType));
			}

			Document.insert("hydratedAt".to_string(), json!(NowMillis()));

			Document.insert("state".to_string(), json!("hydrated"));
		})
	);

	let _ = URI;

	Some(Normalized)
}

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	NowMillis::Fn as NowMillis,
	ReverseRequest::Fn as ReverseRequest,
};
