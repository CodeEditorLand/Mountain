//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::WhenExpression: parsed form of a when clause

/// Parsed form of a when clause.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Enum {

	/// Constant true.
	True,

	/// Constant false.
	False,

	/// Bare context key: truthy test.
	Defined(String),

	/// Logical negation.
	Not(Box<Enum>),

	/// Conjunction of sub-expressions.
	And(Vec<Enum>),

	/// Disjunction of sub-expressions.
	Or(Vec<Enum>),

	/// `key == literal` (string-coerced comparison).
	Equals(String, String),

	/// `key != literal`.
	NotEquals(String, String),

	/// `key =~ /pattern/flags`.
	Matches(String, String, bool),

	/// `key < n`, `key <= n`, `key > n`, `key >= n`.
	Compare(String, CompareOperator, f64),

	/// `key in otherKey` / `key not in otherKey`.
	In(String, String, bool),
}

use super::CompareOperator::Enum as CompareOperator;
