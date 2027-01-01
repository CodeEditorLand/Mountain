//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Field::Flag: field/index boolean reader

/// Returns the boolean at object field `Key` or positional index `Index`.
pub fn Fn(Params: &Value, Key: &str, Index: usize) -> bool {
	super::At::Fn(Params, Key, Index).and_then(Value::as_bool).unwrap_or(false)
}

use serde_json::Value;
