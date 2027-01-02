//! # LibraryMountain::IPC::CommandRuntime::Decode::Validate: schema-derived validation adapter
//!
//! ## Contract
//!
//! - Compiled only with the `ReactorCodecs` feature. `Fn(wire, arguments)`
//!   resolves a `ReactorCodecs::DescriptorCodec` for `wire` and validates the
//!   raw wire arguments with `Validate_Args_For_Decode` (descriptor `ArgSource`
//!   aware, optional-bool coercion compatible). An unsupported wire (no codec)
//!   returns `Ok(())`.
//! - Codec resolution (`Codec_For`) delegates directly to
//!   `ReactorCodecs::DescriptorCodec::For(wire)`. That central table is derived
//!   from every compiled command descriptor table: with `ReactorDomainCommands`
//!   enabled it includes all 158 domain rows through
//!   `DescriptorCodec::From_Domain_Descriptor`, which keeps each declared
//!   `ArgSpec` name, required flag and `ArgSource` (`From_Domain_ArgSource`)
//!   and maps its `ArgKind` through the shared `Shape_For_Domain_ArgKind`
//!   (`String` -> string, `JSON` -> any, `Bool` -> boolean, `Number` -> number,
//!   `Path` -> string or a `fsPath`/`path`/`external` string object, `Content`
//!   -> string, array or `{ buffer?: string | any[] }`), with result shape
//!   `Any` and `result_layout` kept as metadata. When `ReactorCommands` is also
//!   enabled the table additionally holds the twelve `file:*` wires, which are
//!   disjoint from the domain wires. `For` returns `None` only for a wire in
//!   neither compiled table.
//! - No local fallback is retained: this module exists only under
//!   `ReactorCodecs` inside the `ReactorDomainCommands` module, so the central
//!   table always covers every compiled domain row. The derivation is dynamic,
//!   so adding a domain descriptor row needs no edit here.
//! - All 158 domain wires are validated; none is skipped. The 99 rows mapped by
//!   `Decode::Fn`'s descriptor-driven match and the 56 rows mapped by
//!   `Decode::Remaining` are both validated after their manual decode succeeds.
//!   Every declared domain argument is a positional `JSON`, `String`, `Number`
//!   or `Bool` slot (no row declares `Path` or `Content`) and each shape is
//!   exactly the acceptance rule of the manual decoder:
//!   - `JSON` -> `Any` accepts every JSON value including `null`;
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
//!   - the 56 `Decode::Remaining` rows declare only `String` and optional
//!     `JSON` positional slots (the wave-8 `git:*` and `tasks:*` rows add
//!     optional `JSON` leading slots, the literal `localPty` atoms plus
//!     `debug:asDebugSourceUri` declare only optional `JSON` slots, and the
//!     wave-9 `localPty` relay / workspace lifecycle rows declare only optional
//!     `JSON` slots): handler-lenient parameters (`when`, keybinding context,
//!     URI arrays, decoration payloads, `localPty` ids and signals and the
//!     debug source/session payloads) are relaxed to `JSON`, so the derived
//!     codec accepts every argument vector `Decode::Remaining` accepts.
//! - `Decode::Fn::Fn::<S>` calls this adapter only after the manual typed
//!   decode (either the descriptor-driven match or `Decode::Remaining`) has
//!   returned `Ok(Some(command))`, so inputs the manual decoder rejects keep
//!   their exact existing error strings (including `Decode::Remaining`'s
//!   handler strings); a codec failure is returned as the structured
//!   `CodecError` rendered with `Display`, and no command is produced.
//!
//! ## Limits
//!
//! - Validation is a consistency gate between the descriptor table, the manual
//!   decoder and the derived codec; it is not a second decoder and never
//!   rewrites an existing decode error.
//! - `Codec_For` exposes only the central table's compiled rows: a row gated
//!   out by `ReactorDomainCommands` or `ReactorCommands` is absent from both
//!   the decoder and the codec table. There is no per-wire list or local
//!   fallback in this module.
//! - Result values are not validated (`Shape::Any`), matching descriptor
//!   codecs.
//! - Without `ReactorCodecs` this module does not exist and `Decode::Fn::Fn`
//!   compiles to the original manual path.

/// Resolves the descriptor codec for `Wire` from the central
/// `ReactorCodecs::DescriptorCodec` table; `None` when the compiled tables do
/// not know the wire.
pub fn Codec_For(Wire: &str) -> Option<DescriptorCodec> {
	DescriptorCodec::For(Wire)
}

/// Validates `Arguments` for `Wire` with the decode-compatible descriptor
/// codec.
///
/// # Errors
///
/// Returns the structured `CodecError` when a declared argument is missing or
/// does not match its derived shape under decode-compatible rules.
pub fn Fn(Wire: &str, Arguments: &[Value]) -> Result<(), CodecError> {
	let Some(Codec) = Codec_For(Wire) else {
		return Ok(());
	};

	Codec.Validate_Args_For_Decode(Arguments)
}

#[cfg(all(test, feature = "ReactorDomainCommands"))]
mod Test;

use serde_json::Value;
use Reactor::Codec::CodecError::CodecError;

use crate::IPC::ReactorCodecs::DescriptorCodec;