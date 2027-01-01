//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::WhenExpression: parsed form of a when clause

/// Parsed form of a when clause.
///
/// `Parse::Fn` returns this tree already normalized in the same shape as VS
/// Code's `ContextKeyExpr.deserialize`: `And`/`Or` are flattened, sorted and
/// deduplicated, `Or` is distributed out of `And`, constants are folded and
/// `Not` only wraps a leaf (`Defined` or `Matches`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ContractWhenExpression {

	/// Constant true.
	True,

	/// Constant false.
	False,

	/// Bare context key: truthy test.
	Defined(String),

	/// Logical negation of a leaf (`!key` or `!(key =~ /pattern/flags)`).
	Not(Box<ContractWhenExpression>),

	/// Conjunction of sub-expressions (never contains an `Or`).
	And(Vec<ContractWhenExpression>),

	/// Disjunction of sub-expressions.
	Or(Vec<ContractWhenExpression>),

	/// `key == literal` (string-coerced comparison).
	Equals(String, String),

	/// `key != literal`.
	NotEquals(String, String),

	/// `key =~ /pattern/flags` with normalized flags (subset of `i`, `m`, `s`
	/// in canonical order).
	Matches(String, String, String),

	/// `key < n`, `key <= n`, `key > n`, `key >= n`.
	Compare(String, CompareOperator, CompareOperand),

	/// `key in otherKey` / `key not in otherKey`.
	In(String, String, bool),
}

use super::{
	CompareOperand::ContractCompareOperand as CompareOperand,
	CompareOperator::ContractCompareOperator as CompareOperator,
};
