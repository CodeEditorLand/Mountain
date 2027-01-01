//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Embeddings::RefreshEmbeddingModelSet: embedding model-set refresh

/// Recomputes the embedding-model set and notifies the ext host only when it
/// changed.
///
/// State machine: ProviderRegistered -> ModelsChanged -> Notified; the last
/// announced model-id set is persisted at
/// `SelectedModels["embeddingModelIds"]` so a re-registration that leaves the
/// set unchanged does not spin listeners.
pub async fn Fn(run_time:&Arc<ApplicationRunTime>) {

	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let IDs = super::CollectEmbeddingModelIDs::Fn(State);

	let mut Previous:Vec<String> = State
		.SelectedModels
		.Get("embeddingModelIds")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Previous.sort();

	Previous.dedup();

	if Previous == IDs {
		return;
	}

	crate::MainThreadWrite!(
		State.SelectedModels,

		Insert("embeddingModelIds".to_string(), json!(IDs.clone()))
	);

	super::NotifyEmbeddingModelsChanged::Fn(IDs).await;
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
