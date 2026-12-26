//! # LibraryMountain::IPC::ReactorDomainCommands::Decode::Validate: schema-derived validation adapter
//!
//! ## Contract
//!
//! - Compiled only with the `ReactorCodecs` feature. `Fn(wire, arguments)`
//!   resolves a `ReactorCodecs::DescriptorCodec` for `wire` and validates the
//!   raw wire arguments with `Validate_Args_For_Decode` (descriptor `ArgSource`
//!   aware, optional-bool coercion compatible). An unsupported wire (no codec)
//!   returns `Ok(())`.
//! - Codec resolution order (`Codec_For`):
//!   1. `ReactorCodecs::DescriptorCodec::For(wire)` when it returns a codec.
//!      That table is derived from `ReactorCommands::Descriptor::All::Fn()`
//!      (the twelve `file:*` rows), so today it returns `None` for all 120
//!      `ReactorDomainCommands` wires.
//!   2. Otherwise the codec is derived from
//!      `ReactorDomainCommands::Descriptor::Find::Fn(wire)`: every declared
//!      `ArgSpec` keeps its name, required flag and `ArgSource` and gets the
//!      structural shape of its `ArgKind` (`String` -> string, `Json` -> any,
//!      `Bool` -> boolean, `Number` -> number, `Path` -> string or a
//!      `fsPath`/`path`/`external` string object, `Content` -> string, array or
//!      `{ buffer?: string | any[] }`), the result shape is `Any` and
//!      `result_layout` is kept as metadata. `Shape_Of` mirrors
//!      `ReactorCodecs::Shape_For_ArgKind`.
//! - All 120 domain wires are validated; none is skipped. The 102 rows mapped
//!   by `Decode::Fn`'s descriptor-driven match and the 18 rows mapped by
//!   `Remaining::Decode` are both validated after their manual decode succeeds.
//!   Every declared domain argument is a positional `Json`, `String`, `Number`
//!   or `Bool` slot (no row declares `Path` or `Content`) and each shape is
//!   exactly the acceptance rule of the manual decoder:
//!   - `Json` -> `Any` accepts every JSON value including `null`;
//!   - `String`, `Number` and `Bool` accept only their JSON kind; an optional
//!     boolean accepts any value in decode-compatible mode because `DecodeArg`
//!     coerces a present non-boolean to `false`;
//!   - an optional argument absent from the wire is skipped by the codec,
//!     matching the manual decoder's defaults (`""`, `0`, `false`,
//!     `Value::Null`, `"Output"`, `"notification"`, `[]`, `true`);
//!   - extra positional arguments beyond the declared slots are ignored, as
//!     they are by `Decode::Argument` and the native handlers;
//!   - the verbatim `arguments` vectors carried by the six search query rows
//!     and `localPty:createProcess` / `localPty:resize` are checked only on
//!     their declared leading slots; the handlers keep their own acceptance
//!     rules for the rest;
//!   - the 18 `Remaining::Decode` rows declare only required leading `String`
//!     slots and optional `Json` slots: handler-lenient parameters (`when`,
//!     keybinding context, URI arrays, decoration payloads and `localPty` ids)
//!     are relaxed to `Json`, so the derived codec accepts every argument
//!     vector `Remaining::Decode` accepts.
//! - `Decode::Fn::Fn` calls this adapter only after the manual typed decode
//!   (either the descriptor-driven match or `Remaining::Decode`) has returned
//!   `Ok(Some(command))`, so inputs the manual decoder rejects keep their exact
//!   existing error strings (including `Remaining::Decode`'s handler strings);
//!   a codec failure is returned as the structured `CodecError` rendered with
//!   `Display`, and no command is produced.
//!
//! ## Limits
//!
//! - Validation is a consistency gate between the descriptor table, the manual
//!   decoder and the derived codec; it is not a second decoder and never
//!   rewrites an existing decode error.
//! - `ReactorCodecs::DescriptorCodec::For` does not cover domain wires yet;
//!   until it does, `Codec_For` derives the domain codec here from the same
//!   descriptor table through the public `ReactorCodecs` codec types. When
//!   `For` starts returning a codec for a domain wire it takes precedence.
//! - Result values are not validated (`Shape::Any`), matching descriptor
//!   codecs.
//! - Without `ReactorCodecs` this module does not exist and `Decode::Fn::Fn`
//!   compiles to the original manual path.

/// Resolves the descriptor codec for `Wire`: the `ReactorCodecs` table codec
/// when present, otherwise the equivalent codec derived from the
/// `ReactorDomainCommands` descriptor row; `None` when neither table knows the
/// wire.
pub fn Codec_For(Wire:&str) -> Option<DescriptorCodec> {
	if let Some(Codec) = DescriptorCodec::For(Wire) {
		return Some(Codec);
	}

	Domain_Codec(Wire)
}

/// Validates `Arguments` for `Wire` with the decode-compatible descriptor
/// codec.
///
/// # Errors
///
/// Returns the structured `CodecError` when a declared argument is missing or
/// does not match its derived shape under decode-compatible rules.
pub fn Fn(Wire:&str, Arguments:&[Value]) -> Result<(), CodecError> {
	let Some(Codec) = Codec_For(Wire) else {
		return Ok(());
	};

	Codec.Validate_Args_For_Decode(Arguments)
}

/// Derives the descriptor codec for one `ReactorDomainCommands` row.
fn Domain_Codec(Wire:&str) -> Option<DescriptorCodec> {
	let Descriptor = super::super::Descriptor::Find::Fn(Wire)?;

	let Args = Descriptor
		.args
		.iter()
		.map(|Spec| {
			DescriptorArg {
				name:Spec.name.to_string(),

				shape:Shape_Of(Spec.kind),

				required:Spec.required,

				source:Source_Of(Spec.source),
			}
		})
		.collect();

	Some(DescriptorCodec {
		wire:Descriptor.wire.to_string(),

		args:Args,

		result:Shape::Any,

		result_layout:Descriptor.result_layout.to_string(),
	})
}

/// Maps a domain argument source onto the codec's source metadata.
fn Source_Of(Source:ArgSource::Enum) -> DescriptorArgSource {
	match Source {
		ArgSource::Enum::Positional(Index) => {
			DescriptorArgSource::Positional(Index)
		},

		ArgSource::Enum::Named(Key) => DescriptorArgSource::Named(Key),

		ArgSource::Enum::Field { index, key } => {
			DescriptorArgSource::Field { index, key }
		},
	}
}

/// Structural shape for one domain argument kind; mirrors
/// `ReactorCodecs::Shape_For_ArgKind`.
fn Shape_Of(Kind:ArgKind::Enum) -> Shape {
	match Kind {
		ArgKind::Enum::Path => {
			Shape::Union(vec![
				Shape::String,
				Shape::Object(vec![(
					"fsPath".to_string(),
					Shape::String,
					false,
				)]),
				Shape::Object(vec![("path".to_string(), Shape::String, false)]),
				Shape::Object(vec![(
					"external".to_string(),
					Shape::String,
					false,
				)]),
			])
		},

		ArgKind::Enum::String => Shape::String,

		ArgKind::Enum::Json => Shape::Any,

		ArgKind::Enum::Bool => Shape::Boolean,

		ArgKind::Enum::Number => Shape::Number,

		ArgKind::Enum::Content => {
			Shape::Union(vec![
				Shape::String,
				Shape::Array(Box::new(Shape::Any)),
				Shape::Object(vec![(
					"buffer".to_string(),
					Shape::Union(vec![
						Shape::String,
						Shape::Array(Box::new(Shape::Any)),
					]),
					true,
				)]),
			])
		},
	}
}

#[cfg(test)]
mod Test;

use serde_json::Value;
use Reactor::Codec::{CodecError, Shape};

use crate::IPC::ReactorCodecs::{
	DescriptorArg,
	DescriptorArgSource,
	DescriptorCodec,
};
use super::super::Descriptor::{ArgKind, ArgSource};
