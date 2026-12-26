//! # CreateEffectForRequest::SCM::Params::StringParamOf: string value reader

/// Reads a string value from an object field or a positional slot.
pub(in super::super) fn Fn(Parameters:&Value, Key:&str, Index:usize) -> String {

	Parameters
		.get(Key)
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, Index))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt;
