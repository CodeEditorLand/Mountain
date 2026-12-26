//! # LibraryMountain::IPC::ReactorCommands::Decode::DecodeArg: validate and decode one argument
//!
//! ## Contract
//!
//! - `Path` delegates to `PathExtraction::Fn::Fn` so plain strings, `fsPath`,
//!   `path` and `file://` `external` decode exactly as the existing handlers
//!   do.
//! - `Content` delegates to `BufferBytes::Fn` so strings, byte arrays and `{
//!   buffer }` objects decode exactly as `FileWriteNative` does.
//! - `String`, `Json`, `Bool` and `Number` validate the JSON shape; a mismatch
//!   names the argument. An optional `Bool` that is absent or not a boolean
//!   decodes as `false`, matching the handlers' `Flagged` + `Default` reads.
//!
//! ## Limits
//!
//! - Only `Path` and `Content` values feed this slice's `Command` variants;
//!   other kinds are validated for descriptors that may be added later.

/// Validates one raw argument against its declared kind and returns its
/// decoded typed value.
///
/// # Errors
///
/// Returns the path-extraction error for an invalid `Path`, or a named
/// shape error for any other mismatched kind, or the content-decoder error for
/// an invalid `Content`.
pub fn Fn(
	Spec:&ArgSpec::Struct,

	Value:&Value,
) -> Result<DecodedValue::Enum, String> {

	match Spec.kind {
		ArgKind::Enum::Path => ExtractPath(Value).map(DecodedValue::Enum::Text),

		ArgKind::Enum::String => {
			Value
				.as_str()
				.map(|Text| DecodedValue::Enum::Text(Text.to_owned()))
				.ok_or_else(|| {
					format!("Argument {} must be a string", Spec.name)
				})
		},

		ArgKind::Enum::Json => Ok(DecodedValue::Enum::Text(Value.to_string())),

		ArgKind::Enum::Bool => {
			match Value.as_bool() {
				Some(Flag) => Ok(DecodedValue::Enum::Bool(Flag)),

				None if Spec.required => {
					Err(format!("Argument {} must be a boolean", Spec.name))
				},

				None => Ok(DecodedValue::Enum::Bool(false)),
			}
		},

		ArgKind::Enum::Number => {
			Value
				.as_number()
				.map(|Number| DecodedValue::Enum::Text(Number.to_string()))
				.ok_or_else(|| {
					format!("Argument {} must be a number", Spec.name)
				})
		},

		ArgKind::Enum::Content => {
			DecodeContent(Value).map(DecodedValue::Enum::Bytes)
		},
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Shared::Utilities::{
	Path::PathExtraction::Fn::Fn as ExtractPath,
	Wire::BufferBytes::Fn as DecodeContent,
};

use super::{
	super::Descriptor::{ArgKind, ArgSpec},
	DecodedValue,
};
