//! # Model::Expression::Logic: a boolean connective the consumer has a lowering for.

/// A boolean connective the consumer has a lowering for.
#[derive(Deserialize)]
pub(crate) enum ExpressionLogic {

	/// `a && b`
	And,

	/// `a || b`
	Or,
}

use serde::Deserialize;
