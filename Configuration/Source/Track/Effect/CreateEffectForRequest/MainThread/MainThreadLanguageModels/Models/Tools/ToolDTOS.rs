//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::ToolDTOs: sorted tool DTO list

/// Builds the sorted ext-host tool DTO list for the current registry.
pub(crate) fn Fn(State: &LanguageModelState) -> Vec<Value> {
	let mut Tools: Vec<Value> = State
		.Tools
		.Values()
		.into_iter()
		.filter_map(|Entry| super::ToolDTOOf::Fn(&Entry))
		.collect();

	Tools.sort_by(|Left, Right| {
		let LeftID = Left.get("id").and_then(Value::as_str).unwrap_or("");

		LeftID.cmp(Right.get("id").and_then(Value::as_str).unwrap_or(""))
	});

	Tools
}

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::FeaturesLanguageModelState as LanguageModelState;
