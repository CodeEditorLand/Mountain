//! # LibraryMountain::IPC::ReactorCodecs::ArgShape: `ArgKind` to `Shape` mapping
//!
//! ## Contract
//!
//! - `Shape_For_ArgKind` maps every `ReactorCommands::Descriptor::ArgKind`
//!   variant to the structural shape its decoded value has:
//!   - `Path` and `String` -> `Shape::String` (plain string form only; Uri-like
//!     objects accepted by `PathExtraction` are not modeled here);
//!   - `Json` -> `Shape::Any`;
//!   - `Bool` -> `Shape::Boolean`;
//!   - `Number` -> `Shape::Number`;
//!   - `Content` -> `string | number[] | { buffer: string | number[] }`,
//!     matching `BufferBytes` (UTF-8 string, byte-number array, `{ buffer:
//!     [u8...] }` or `{ buffer: "<base64>" }`).
//! - This mapping is the single source of argument shapes for both
//!   `DescriptorCodec` and the synthesized command descriptor parameters of
//!   `MethodCodec`.
//!
//! ## Limits
//!
//! - Structural only: byte values are not range-checked (`300` and `1.5` are
//!   JSON numbers and pass the content union), and base64 text is not decoded.
//! - No per-wire or per-method special cases exist.

use Reactor::Codec::Shape;

use crate::IPC::ReactorCommands::Descriptor::ArgKind;

/// Structural shape for one declared argument kind.
pub fn Shape_For_ArgKind(Kind:ArgKind::Enum) -> Shape {
	match Kind {
		ArgKind::Enum::Path | ArgKind::Enum::String => Shape::String,

		ArgKind::Enum::Json => Shape::Any,

		ArgKind::Enum::Bool => Shape::Boolean,

		ArgKind::Enum::Number => Shape::Number,

		ArgKind::Enum::Content => {
			Shape::Union(vec![
				Shape::String,
				Shape::Array(Box::new(Shape::Number)),
				Shape::Object(vec![(
					"buffer".to_string(),
					Shape::Union(vec![
						Shape::String,
						Shape::Array(Box::new(Shape::Number)),
					]),
					false,
				)]),
			])
		},
	}
}
