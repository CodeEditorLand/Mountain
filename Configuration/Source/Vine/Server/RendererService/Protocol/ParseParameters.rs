//! # LibraryMountain::Vine::Server::RendererService::Protocol::ParseParameters: parameter parsing
//!
//! ## Contract
//!
//! - `Fn(Parameter) -> Result<Value, String>`: parses a parameter payload with
//!   the same empty/null/object fast paths as `MountainService`: `""` and
//!   `"null"` are `Value::Null`, `"{}"` is an empty object, everything else is
//!   decoded through `Hosted::Boundary::Decode`.
//!
//! ## Limits
//!
//! - Maps boundary/serde errors to their string form.

/// Parses a parameter payload with the same empty/null/object fast paths as
/// `MountainService`: `""` and `"null"` are `Value::Null`, `"{}"` is an empty
/// object, everything else is JSON.
pub(in super::super) fn Fn(Parameter:&[u8]) -> Result<Value, String> {

	match Parameter {
		b"" | b"null" => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Vine:ParseParameters:Empty",
				),
			)
		},

		b"{}" => Ok(Value::Object(serde_json::Map::new())),

		_ => {
			Hosted::Boundary::Decode::Fn(
				std::str::from_utf8(Parameter)
					.map_err(|Error| Error.to_string())?,

				&Hosted::Boundary::Limit::Default(),
			)
			.map_err(|Error| Error.to_string())
		},
	}
}

use serde_json::Value;
