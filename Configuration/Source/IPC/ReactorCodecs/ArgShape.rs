//! # LibraryMountain::IPC::ReactorCodecs::ArgShape: `ArgKind` to `Shape` mapping
//!
//! ## Contract
//!
//! - `Shape_For_ArgKind` maps every `ReactorCommands::Descriptor::ArgKind`
//!   variant to the structural shape its decoded value has:
//!   - `Path` -> `string | { fsPath: string } | { path: string } |
//!     { external: string }`: a plain path string or a URI-like object carrying
//!     one of the string fields `PathExtraction` reads (extra fields are
//!     allowed). The structural shape is a superset: `PathExtraction` still
//!     enforces non-empty `fsPath`/`path` and the `file://` prefix on
//!     `external`, so an object such as `{}` fails validation only when the
//!     runtime decoder rejects it;
//!   - `String` -> `Shape::String`;
//!   - `Json` -> `Shape::Any`;
//!   - `Bool` -> `Shape::Boolean`;
//!   - `Number` -> `Shape::Number`;
//!   - `Content` -> `string | any[] | { buffer?: string | any[] }`, matching
//!     every payload `BufferBytes` accepts: a UTF-8 string, any array (only
//!     unsigned integer elements become bytes; other elements are dropped), an
//!     object with `{ buffer: [u8...] }` or `{ buffer: "<base64>" }`, or an
//!     object without `buffer` (serialized to JSON bytes). Non-string/non-array
//!     `buffer` values and non-string/array/object payloads are rejected, just
//!     as `BufferBytes` rejects them.
//! - This mapping is the single source of argument shapes for both
//!   `DescriptorCodec` and the synthesized command descriptor parameters of
//!   `MethodCodec`.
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

use crate::IPC::ReactorCommands::Descriptor::ArgKind;

/// Structural shape for one declared argument kind.
pub fn Shape_For_ArgKind(Kind:ArgKind::Enum) -> Shape {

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
