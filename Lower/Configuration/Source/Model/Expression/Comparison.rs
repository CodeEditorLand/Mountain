//! # Model::Expression::Comparison: a comparison the consumer has a lowering for.

/// A comparison the consumer has a lowering for.
#[derive(Deserialize)]
pub(crate) enum ExpressionComparison {

	/// `a < b`
	LessThan,

	/// `a <= b`
	LessThanOrEqual,

	/// `a > b`
	GreaterThan,

	/// `a >= b`
	GreaterThanOrEqual,

	/// `a === b`
	StrictEqual,

	/// `a !== b`
	StrictNotEqual,

	/// `a == b`
	Equal,

	/// `a != b`
	NotEqual,
}

use serde::Deserialize;
