//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Location::Path: path text reader

/// Returns the filesystem path text of `Params` (bare string, `{path}`, or a
/// positional URI).
pub fn Fn(Params: &Value) -> String {
	match Params {
		Value::Array(_) => super::super::Resource::URI::Fn(Params),

		Value::String(Text) => Text.clone(),

		Value::Object(Map) => {
			match Map.get("path") {
				Some(Value::String(Text)) => Text.clone(),

				Some(Other) => {
					super::super::Resource::URI_Value::Fn(Some(Other))
				},

				None => String::new(),
			}
		},

		_ => String::new(),
	}
}

use serde_json::Value;
