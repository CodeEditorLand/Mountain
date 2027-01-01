//! # Model::Shape::Field: one owned field.

/// One owned field.
#[derive(Deserialize)]
pub(crate) struct ShapeField {
	/// The field name, in upstream spelling.
	pub(crate) Name: String,

	/// The projected type.
	pub(crate) Type: String,
}

use serde::Deserialize;
