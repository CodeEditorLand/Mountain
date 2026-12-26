//! # Model::Shape::Module: the types one projection selects.

/// The types one projection selects.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The selected types, in source order.
	pub(crate) Type:Vec<Type>,
}

use serde::Deserialize;

use super::Type::Struct as Type;
