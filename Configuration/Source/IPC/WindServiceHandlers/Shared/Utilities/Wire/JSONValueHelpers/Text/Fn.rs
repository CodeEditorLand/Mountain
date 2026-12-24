//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Text::Fn: coercer
//!

/// Extracts a string from a JSON string or a URI payload object
/// (`external` or `path`).
pub fn Fn(Value:&Value) -> Option<String> {
	M!(Value
		|> Str
		|> Map(str::to_string)
		|> Or_Else(|| M!(Value
			|> Key("external")
			|> Texted
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Value
			|> Key("path")
			|> Texted
			|> Map(str::to_string))))
}

use serde_json::Value;
