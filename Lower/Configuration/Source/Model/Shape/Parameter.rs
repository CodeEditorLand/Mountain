//! # Model::Shape::Parameter: one operation parameter.

/// One operation parameter.
#[derive(Deserialize)]
pub(crate) struct ShapeParameter {
	/// The parameter name, in upstream spelling.
	pub(crate) Name: String,

	/// The projected type.
	pub(crate) Type: String,

	/// The upstream default, when the parameter has one.
	pub(crate) Default: Option<Expression>,

	/// Whether the body writes to it, so the binding must be `mut`.
	#[serde(default)]
	pub(crate) Mutable: bool,
}

use serde::Deserialize;

use crate::Model::Expression::Expression::ExpressionExpression as Expression;
