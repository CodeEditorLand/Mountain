//! # Model::Shape::Module: the types one projection selects.

use serde::Deserialize;

use super::Type::Struct as Type;

/// The types one projection selects.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The selected types, in source order.
	pub(crate) Type:Vec<Type>,
}
