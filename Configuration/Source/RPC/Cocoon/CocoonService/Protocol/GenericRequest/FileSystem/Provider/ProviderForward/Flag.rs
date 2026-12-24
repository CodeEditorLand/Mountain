//! # GenericRequest::FileSystem::Provider::ProviderForward::Flag: boolean flag reader

use serde_json::Value;

/// Reads a boolean flag from the top-level object or from `options`/`opts`.
pub fn Fn(Params:&Value, Key:&str, Default:bool) -> bool {
	let Direct = Params.get(Key).and_then(Value::as_bool);

	let Nested = Params
		.get("options")
		.or_else(|| Params.get("opts"))
		.and_then(|Options| Options.get(Key))
		.and_then(Value::as_bool);

	Direct.or(Nested).unwrap_or(Default)
}
