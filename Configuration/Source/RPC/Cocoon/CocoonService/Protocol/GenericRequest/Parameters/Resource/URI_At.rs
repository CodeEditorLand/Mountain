//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::URI_At: positional URI reader

/// Returns the URI text at positional index `Index`.
pub fn Fn(Params: &Value, Index: usize) -> String {
	match Params {
		Value::Array(Items) => super::URI_Value::Fn(Items.get(Index)),

		_ => String::new(),
	}
}

use serde_json::Value;
