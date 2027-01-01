//! # Model::Expression::RecordField: one named value in a record literal.

/// One named value in a record literal.
#[derive(Deserialize)]
pub(crate) struct ExpressionRecordField {
	/// The key, in upstream spelling.
	pub(crate) Name: String,

	/// The value.
	pub(crate) Value: Expression,
}

use serde::Deserialize;

use super::Expression::ExpressionExpression as Expression;
