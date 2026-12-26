//! # Model::Expression::RecordField: one named value in a record literal.

/// One named value in a record literal.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The key, in upstream spelling.
	pub(crate) Name:String,

	/// The value.
	pub(crate) Value:Expression,
}

use serde::Deserialize;

use super::Expression::Enum as Expression;
