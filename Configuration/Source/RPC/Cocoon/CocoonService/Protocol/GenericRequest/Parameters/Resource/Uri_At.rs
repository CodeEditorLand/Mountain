//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::Uri_At: positional URI reader

use serde_json::Value;

/// Returns the URI text at positional index `Index`.
pub fn Fn(Params:&Value, Index:usize) -> String {
	match Params {
		Value::Array(Items) => super::Uri_Value::Fn(Items.get(Index)),

		_ => String::new(),
	}
}
