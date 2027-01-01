//! # LibraryMountain::IPC::ReactorCodecs::ArgShape: `ArgKind` to `Shape` mapping
//!
//! ## Contract
//!
//! - `Shape_For_ArgKind` maps every `CommandDescriptor::ArgKind`
//!   variant and `Shape_For_Domain_ArgKind` maps every
//!   `CommandDescriptor::ArgKind` variant to the structural
//!   shape its decoded value has. Both functions share one shape table:
//!   - `Path` -> `string | { fsPath: string } | { path: string } |
//!     { external: string }`: a plain path string or a URI-like object carrying
//!     one of the string fields `PathExtraction` reads (extra fields are
//!     allowed). The structural shape is a superset: `PathExtraction` still
//!     enforces non-empty `fsPath`/`path` and the `file://` prefix on
//!     `external`, so an object such as `{}` fails validation only when the
//!     runtime decoder rejects it;
//!   - `String` -> `Shape::String`;
//!   - `JSON` -> `Shape::Any`;
//!   - `Bool` -> `Shape::Boolean`;
//!   - `Number` -> `Shape::Number`;
//!   - `Content` -> `string | any[] | { buffer?: string | any[] }`, matching
//!     every payload `BufferBytes` accepts: a UTF-8 string, any array (only
//!     unsigned integer elements become bytes; other elements are dropped), an
//!     object with `{ buffer: [u8...] }` or `{ buffer: "<base64>" }`, or an
//!     object without `buffer` (serialized to JSON bytes). Non-string/non-array
//!     `buffer` values and non-string/array/object payloads are rejected, just
//!     as `BufferBytes` rejects them.
//! - `Shape_For_ArgKind` is compiled only with `ReactorCommands`;
//!   `Shape_For_Domain_ArgKind` only with `ReactorDomainCommands`.
//! - This mapping is the single source of argument shapes for `DescriptorCodec`
//!   (both the `ReactorCommands` and `ReactorDomainCommands` rows) and the
//!   synthesized command descriptor parameters of `MethodCodec`.
//!
//! ## Limits
//!
//! - Structural only: byte values are not range-checked (`300`, `-1`, `1.5` and
//!   non-numbers pass the content array shape and are dropped/truncated by
//!   `BufferBytes`), and base64 text is not decoded.
//! - The `Path` object shape does not require a non-empty field or the `file://`
//!   scheme; those remain runtime decoder rules.
//! - `Bool` is always `Shape::Boolean`. The optional-bool coercion of
//!   `DecodeArg` is modeled by `DescriptorCodec`'s decode-compatible validation
//!   mode, not by this kind mapping.
//! - No per-wire or per-method special cases exist.

use Reactor::Codec::Shape;

#[cfg(feature = "ReactorCommands")]
use crate::IPC::CommandDescriptor::ArgKind;

#[cfg(feature = "ReactorDomainCommands")]
use crate::IPC::CommandDescriptor::ArgKind as Domain_ArgKind;

/// Structural shape for one `Path` argument.
fn Path_Shape() -> Shape {

	Shape::Union(vec![
		Shape::String,

		Shape::Object(vec![("fsPath".to_string(), Shape::String, false)]),

		Shape::Object(vec![("path".to_string(), Shape::String, false)]),

		Shape::Object(vec![("external".to_string(), Shape::String, false)]),
	])
}

/// Structural shape for one `Content` argument.
fn Content_Shape() -> Shape {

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
}

/// Structural shape for one declared `ReactorCommands` argument kind.
#[cfg(feature = "ReactorCommands")]
pub fn Shape_For_ArgKind(Kind:ArgKind::ArgumentKind) -> Shape {

	match Kind {
		ArgKind::ArgumentKind::Path => Path_Shape(),

		ArgKind::ArgumentKind::String => Shape::String,

		ArgKind::ArgumentKind::JSON => Shape::Any,

		ArgKind::ArgumentKind::Bool => Shape::Boolean,

		ArgKind::ArgumentKind::Number => Shape::Number,

		ArgKind::ArgumentKind::Content => Content_Shape(),
	}
}

/// Structural shape for one declared `ReactorDomainCommands` argument kind.
#[cfg(feature = "ReactorDomainCommands")]
pub fn Shape_For_Domain_ArgKind(Kind:Domain_ArgKind::ArgumentKind) -> Shape {

	match Kind {
		Domain_ArgKind::ArgumentKind::Path => Path_Shape(),

		Domain_ArgKind::ArgumentKind::String => Shape::String,

		Domain_ArgKind::ArgumentKind::JSON => Shape::Any,

		Domain_ArgKind::ArgumentKind::Bool => Shape::Boolean,

		Domain_ArgKind::ArgumentKind::Number => Shape::Number,

		Domain_ArgKind::ArgumentKind::Content => Content_Shape(),
	}
}
