//! # LibraryMountain::IPC::ReactorCommands::Decode::DecodeArg: validate and decode one argument
//!
//! ## Contract
//!
//! - `Path` delegates to `PathExtraction::Fn::Fn` so plain strings, `fsPath`,
//!   `path` and `file://` `external` decode exactly as the existing handlers
//!   do.
//! - `String`, `Json`, `Bool` and `Number` validate the JSON shape and return
//!   the scalar's string form; a mismatch names the argument.
//!
//! ## Limits
//!
//! - Only `Path` values feed this slice's `Command` variants; other kinds are
//!   validated for descriptors that may be added later.

/// Validates one raw argument against its declared kind and returns its
/// decoded string form.
///
/// # Errors
///
/// Returns the path-extraction error for an invalid `Path`, or a named
/// shape error for any other mismatched kind.
pub fn Fn(Spec:&ArgSpec::Struct, Value:&Value) -> Result<String, String> {
	match Spec.kind {
		ArgKind::Enum::Path => ExtractPath(Value),

		ArgKind::Enum::String => {
			Value.as_str().map(str::to_owned).ok_or_else(|| {
				format!("Argument {} must be a string", Spec.name)
			})
		},

		ArgKind::Enum::Json => Ok(Value.to_string()),

		ArgKind::Enum::Bool => {
			Value.as_bool().map(|Flag| Flag.to_string()).ok_or_else(|| {
				format!("Argument {} must be a boolean", Spec.name)
			})
		},

		ArgKind::Enum::Number => {
			Value.as_number().map(|Number| Number.to_string()).ok_or_else(
				|| format!("Argument {} must be a number", Spec.name),
			)
		},
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as ExtractPath;

use super::super::Descriptor::{ArgKind, ArgSpec};
