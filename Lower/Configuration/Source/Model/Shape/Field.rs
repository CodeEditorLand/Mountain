//! # Model::Shape::Field: one owned field.

use serde::Deserialize;

/// One owned field.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The field name, in upstream spelling.
	pub(crate) Name:String,

	/// The projected type.
	pub(crate) Type:String,
}
