//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Embeddings::CollectEmbeddingModelIds: embedding model identifier collection

/// Collects the registered embedding model identifiers from every
/// `EmbeddingProviders` entry (`model` / `modelId`).
pub(in super::super::super) fn Fn(State:&LanguageModelState) -> Vec<String> {
	let mut Ids:Vec<String> = State
		.EmbeddingProviders
		.Values()
		.into_iter()
		.filter_map(|Entry| {
			Entry
				.get("model")
				.or_else(|| Entry.get("modelId"))
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.filter(|Model| !Model.is_empty())
		.collect();

	Ids.sort();

	Ids.dedup();

	Ids
}

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState;
