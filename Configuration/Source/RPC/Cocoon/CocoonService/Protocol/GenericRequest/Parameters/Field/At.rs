//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Field::At: field/index value reader

use serde_json::Value;

/// Returns the value at object field `Key` or positional array index `Index`.
pub fn Fn<'a>(Params:&'a Value, Key:&str, Index:usize) -> Option<&'a Value> {
	match Params {
		Value::Object(Map) => Map.get(Key),

		Value::Array(Items) => Items.get(Index),

		_ => None,
	}
}
