//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::URI_Field: field/positional URI reader

/// Returns the URI text at object field `Key` or positional index `Index`.
pub fn Fn(Params: &Value, Key: &str, Index: usize) -> String {
	match Params {
		Value::Array(_) => super::URI_At::Fn(Params, Index),

		Value::Object(Map) => super::URI_Value::Fn(Map.get(Key)),

		Value::String(Text) => Text.clone(),

		_ => String::new(),
	}
}

use serde_json::Value;
