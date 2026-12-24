//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::Uri: URI text reader

use serde_json::Value;

/// Returns the URI text of `Params` (bare string, `{uri}`, or first
/// positional).
pub fn Fn(Params:&Value) -> String {
	match Params {
		Value::Array(Items) => super::Uri_Value::Fn(Items.first()),

		_ => super::Uri_Value::Fn(Some(Params)),
	}
}
