//! # Model::Expression::Arithmetic: an arithmetic operation the consumer has a lowering for.

/// An arithmetic operation the consumer has a lowering for.
#[derive(Deserialize)]
pub(crate) enum ExpressionArithmetic {

	/// `a + b` over signed operands.
	Add,

	/// `a - b` over signed operands.
	Subtract,

	/// `a * b` over signed operands.
	Multiply,

	/// `a + b` over unsigned operands, saturating at the domain edge.
	SaturatingAdd,

	/// `a - b` over unsigned operands, saturating at zero.
	SaturatingSubtract,
}

use serde::Deserialize;
