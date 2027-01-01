//! # Lowering::Contract::Context: what a lowering needs to know about the type being emitted.

/// What a lowering needs to know about the type being emitted.
pub(crate) struct ContractContextRow<'a> {
	/// The selected type's name.
	pub(crate) Owner: &'a str,

	/// The selected type's fields, in projected order.
	pub(crate) Field: &'a [Field],

	/// Every type this projection carries, including dependencies.
	pub(crate) Known: &'a [Type],

	/// Static operation names declared by more than one carried type.
	///
	/// A static is emitted as a free function, so two types cannot both own
	/// `lift`. A colliding name is qualified by its type instead - only the
	/// colliding ones, so the ordinary API keeps its plain spelling.
	pub(crate) Collide: &'a BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;

use crate::Model::Shape::{
	Field::ShapeField as Field,
	Type::ModelShapeRow as Type,
};
