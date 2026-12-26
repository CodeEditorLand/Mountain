//! # CreateEffectForRequest::SCM::Params::HandleParamOf: numeric handle reader

/// Reads a numeric handle from an object field or a positional slot.
pub(in super::super) fn Fn(Parameters:&Value, Key:&str, Index:usize) -> u32 {

	Parameters
		.get(Key)
		.and_then(Value::as_u64)
		.map(|Handle| Handle as u32)
		.unwrap_or_else(|| I64At(Parameters, Index) as u32)
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Number::I64At::Fn as I64At;
