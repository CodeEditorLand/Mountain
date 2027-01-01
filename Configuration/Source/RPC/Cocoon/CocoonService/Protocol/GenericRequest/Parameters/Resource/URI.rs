//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource::URI: URI text reader

/// Returns the URI text of `Params` (bare string, `{uri}`, or first
/// positional).
pub fn Fn(Params: &Value) -> String {
	match Params {
		Value::Array(Items) => super::URI_Value::Fn(Items.first()),

		_ => super::URI_Value::Fn(Some(Params)),
	}
}

use serde_json::Value;
