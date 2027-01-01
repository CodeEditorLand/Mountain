//! # LibraryMountain::IPC::CommandRuntime::Decode::DecodeArg: validate and decode one argument
//!
//! ## Contract
//!
//! - `String` requires a JSON string and names the argument on mismatch.
//! - `JSON` accepts any JSON value and returns it verbatim.
//! - `Bool` requires a boolean when the argument is required; an optional
//!   non-boolean decodes as `false`, matching the handlers' `Flagged` +
//!   `Default` reads.
//! - `Number` requires a JSON number and names the argument on mismatch.
//! - `Path` delegates to `PathExtraction::Fn::Fn` and `Content` delegates to
//!   `BufferBytes::Fn` so descriptors declaring those kinds keep the existing
//!   handler acceptance rules.
//!
//! ## Limits
//!
//! - Only the kinds in `CommandDescriptor::ArgKind` are accepted; each mismatch
//!   error names the declared argument.

/// Validates one raw argument against its declared kind and returns its
/// decoded typed value.
///
/// # Errors
///
/// Returns the path-extraction or content-decoder error for an invalid `Path`
/// or `Content`, or a named shape error for any other mismatched kind.
pub fn Fn(
	Spec: &ArgSpec::ArgumentSpec,

	Value: &Value,
) -> Result<DecodedValue::Enum, String> {
	match Spec.kind {
		ArgKind::ArgumentKind::Path => {
			ExtractPath(Value).map(DecodedValue::Enum::Text)
		},

		ArgKind::ArgumentKind::String => {
			Value
				.as_str()
				.map(|Text| DecodedValue::Enum::Text(Text.to_owned()))
				.ok_or_else(|| {
					format!("Argument {} must be a string", Spec.name)
				})
		},

		ArgKind::ArgumentKind::JSON => {
			Ok(DecodedValue::Enum::JSON((*Value).clone()))
		},

		ArgKind::ArgumentKind::Bool => {
			match Value.as_bool() {
				Some(Flag) => Ok(DecodedValue::Enum::Bool(Flag)),

				None if Spec.required => {
					Err(format!("Argument {} must be a boolean", Spec.name))
				},

				None => Ok(DecodedValue::Enum::Bool(false)),
			}
		},

		ArgKind::ArgumentKind::Number => {
			Value
				.as_number()
				.cloned()
				.map(DecodedValue::Enum::Number)
				.ok_or_else(|| {
					format!("Argument {} must be a number", Spec.name)
				})
		},

		ArgKind::ArgumentKind::Content => {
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
	crate::IPC::CommandDescriptor::{ArgKind, ArgSpec},
	DecodedValue,
};
