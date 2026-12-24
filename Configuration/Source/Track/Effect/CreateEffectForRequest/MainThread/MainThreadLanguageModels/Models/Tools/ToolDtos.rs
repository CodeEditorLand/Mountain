//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::ToolDtos: sorted tool DTO list

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState;

/// Builds the sorted ext-host tool DTO list for the current registry.
pub(in super::super::super) fn Fn(State:&LanguageModelState) -> Vec<Value> {
	let mut Tools:Vec<Value> = State
		.Tools
		.Values()
		.into_iter()
		.filter_map(|Entry| super::ToolDtoOf::Fn(&Entry))
		.collect();

	Tools.sort_by(|Left, Right| {
		let LeftID = Left.get("id").and_then(Value::as_str).unwrap_or("");

		let RightID = Right.get("id").and_then(Value::as_str).unwrap_or("");

		LeftID.cmp(RightID)
	});

	Tools
}
