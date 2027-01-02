//! # LibraryMountain::IPC::ReactorCodecs::ParamCodec: one parameter shape
//!
//! ## Contract
//!
//! - `name` is the declared parameter name verbatim, `shape` its parsed type
//!   shape, `optional` the declared `?` flag and `rest` the declared `...`
//!   flag.
//! - `Rest_Element` returns the shape each individual rest value must match:
//!   the element shape of an `Array`/`T[]` rest type, or the shape itself when
//!   the rest type is not an array.
//!
//! ## Limits
//!
//! - Metadata only; no runtime state.

/// One parameter of a derived method codec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamCodec {
	/// Parameter name verbatim from the signature.
	pub name: String,

	/// Structural shape of the parameter type.
	pub shape: Shape,

	/// Whether the parameter is optional (`?`).
	pub optional: bool,

	/// Whether the parameter is variadic (`...`).
	pub rest: bool,
}

impl ParamCodec {
	/// Shape applied to each individual value of a rest parameter.
	pub fn Rest_Element(&self) -> &Shape {
		match &self.shape {
			Shape::Array(Inner) => Inner.as_ref(),

			Other => Other,
		}
	}
}

use Reactor::Codec::Shape::Shape;
