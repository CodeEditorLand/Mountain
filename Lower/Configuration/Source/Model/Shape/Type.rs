//! # Model::Shape::Type: one type the consumer emits.

/// One type the consumer emits.
#[derive(Deserialize)]
pub(crate) struct ModelShapeRow {
	/// The type name.
	pub(crate) Name: String,

	/// The owned fields.
	pub(crate) Field: Vec<Field>,

	/// Every member, lowered or refused.
	pub(crate) Operation: Vec<Operation>,

	/// The variants, when the declaration is an enum rather than a class.
	///
	/// An older plan has no such field and is a class, so the default is empty
	/// and the discriminator is the list itself.
	#[serde(default)]
	pub(crate) Variant: Vec<Variant>,

	/// The service, when the declaration is a `createDecorator` binding.
	#[serde(default)]
	pub(crate) Service: Option<Service>,
}

use serde::Deserialize;

use super::{
	Field::ShapeField as Field,
	Service::ShapeService as Service,
	Variant::ShapeVariant as Variant,
};
use crate::Model::Operation::Operation::OperationOperationRow as Operation;
