//! # LibraryMountain::IPC::ReactorCommands::Decode::Validate: schema-derived validation adapter
//!
//! ## Contract
//!
//! - Compiled only with the `ReactorCodecs` feature. `Fn(wire, arguments)`
//!   looks up `ReactorCodecs::DescriptorCodec::For(wire)` and validates the raw
//!   wire arguments with `Validate_Args_For_Decode` (descriptor `ArgSource`
//!   aware, optional-bool coercion compatible). An unsupported wire (no codec)
//!   returns `Ok(())`.
//! - `Decode::Fn::Fn` calls this adapter only after the manual descriptor
//!   decode has succeeded, so inputs the manual decoder rejects keep their
//!   exact existing error strings and inputs it accepts (URI/path objects,
//!   every `BufferBytes` content form, coerced optional booleans) are never
//!   rejected by the codec. Content is validated structurally on the raw
//!   values, never decoded a second time.
//! - A failure is returned as the structured `CodecError` (path, expected,
//!   actual, message); `Decode::Fn::Fn` renders it with `Display` as its
//!   `String` error.
//!
//! ## Limits
//!
//! - Validation is a consistency gate between the descriptor table, the manual
//!   decoder and the derived codec; it is not a second decoder and never
//!   rewrites an existing decode error.
//! - Without `ReactorCodecs` this module does not exist and `Decode::Fn::Fn`
//!   compiles to the original manual path.

/// Validates `Arguments` for `Wire` with the decode-compatible descriptor
/// codec.
///
/// # Errors
///
/// Returns the structured `CodecError` when a declared argument is missing or
/// does not match its derived shape under decode-compatible rules.
pub fn Fn(Wire:&str, Arguments:&[Value]) -> Result<(), CodecError> {

	let Some(Codec) = crate::IPC::ReactorCodecs::DescriptorCodec::For(Wire)

	else {
		return Ok(());
	};

	Codec.Validate_Args_For_Decode(Arguments)
}

use serde_json::Value;

use Reactor::Codec::CodecError;
