//! # Model::Shape::Variant: one enum variant.

/// One enum variant.
#[derive(Deserialize)]
pub(crate) struct ShapeVariant {
	/// The variant name, in upstream spelling.
	pub(crate) Name: String,

	/// The discriminant the source states.
	pub(crate) Value: i64,

	/// The text, when the source states a string value.
	#[serde(default)]
	pub(crate) Text: Option<String>,
}

use serde::Deserialize;
