//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Field::Text: field/index string reader

/// Returns the string at object field `Key` or positional index `Index`.
pub fn Fn(Params: &Value, Key: &str, Index: usize) -> String {
	super::At::Fn(Params, Key, Index)
		.and_then(|Each| Each.get("value").or(Some(Each)))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

use serde_json::Value;
