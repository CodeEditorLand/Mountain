//! # CreateEffectForRequest::SCM::Params::BoolParamOf: boolean flag reader

/// Reads a boolean flag from an object field or a positional slot.
pub(in super::super) fn Fn(Parameters:&Value, Key:&str, Index:usize) -> bool {

	Parameters
		.get(Key)
		.and_then(Value::as_bool)
		.unwrap_or_else(|| BoolAt(Parameters, Index))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Flag::BoolAt::Fn as BoolAt;
