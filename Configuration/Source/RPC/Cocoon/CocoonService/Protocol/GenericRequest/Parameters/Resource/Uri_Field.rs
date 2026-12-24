//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::Uri_Field: field/positional URI reader

use serde_json::Value;

/// Returns the URI text at object field `Key` or positional index `Index`.
pub fn Fn(Params:&Value, Key:&str, Index:usize) -> String {
	match Params {
		Value::Array(_) => super::Uri_At::Fn(Params, Index),

		Value::Object(Map) => super::Uri_Value::Fn(Map.get(Key)),

		Value::String(Text) => Text.clone(),

		_ => String::new(),
	}
}
