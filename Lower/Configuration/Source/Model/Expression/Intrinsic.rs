//! # Model::Expression::Intrinsic: a qualified intrinsic the consumer has a lowering for.

/// A qualified intrinsic the consumer has a lowering for.
#[derive(Deserialize)]
pub(crate) enum ExpressionIntrinsic {

	/// `Math.max(a, b)`
	Max,

	/// `Math.min(a, b)`
	Min,
}

use serde::Deserialize;
