//! # Model::Shape::Module: the types one projection selects.

/// The types one projection selects.
#[derive(Deserialize)]
pub(crate) struct ShapeModule {
	/// The selected types, in source order.
	pub(crate) Type: Vec<Type>,
}

use serde::Deserialize;

use super::Type::ModelShapeRow as Type;
