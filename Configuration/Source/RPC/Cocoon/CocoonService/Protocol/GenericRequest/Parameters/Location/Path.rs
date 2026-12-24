//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Location::Path: path text reader

use serde_json::Value;

/// Returns the filesystem path text of `Params` (bare string, `{path}`, or a
/// positional URI).
pub fn Fn(Params:&Value) -> String {
	match Params {
		Value::Array(_) => super::super::Resource::Uri::Fn(Params),

		Value::String(Text) => Text.clone(),

		Value::Object(Map) => {
			match Map.get("path") {
				Some(Value::String(Text)) => Text.clone(),

				Some(Other) => {
					super::super::Resource::Uri_Value::Fn(Some(Other))
				},

				None => String::new(),
			}
		},

		_ => String::new(),
	}
}
