//! # CreateEffectForRequest::SCM::Params::OptionalHandleParamOf: optional numeric handle reader

/// Reads an optional numeric handle (`null`/absent clears the selection).
pub(in super::super) fn Fn(
	Parameters:&Value,

	Key:&str,

	Index:usize,
) -> Option<u32> {

	if let Some(Field) = Parameters.get(Key) {
		return match Field {
			Value::Null => None,

			Value::Number(Number) => {
				Number.as_u64().map(|Handle| Handle as u32)
			},

			_ => None,
		};
	}

	if Parameters.is_array() {
		return match Parameters.get(Index) {
			Some(Value::Number(Number)) => {
				Number.as_u64().map(|Handle| Handle as u32)
			},

			_ => None,
		};
	}

	None
}

use serde_json::Value;
