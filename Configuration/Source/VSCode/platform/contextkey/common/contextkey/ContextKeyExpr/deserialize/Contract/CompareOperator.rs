//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperator: relational comparison operator

/// Relational comparison operator in a when-clause expression.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ContractCompareOperator {

	/// `<`.
	Less,

	/// `<=`.
	LessOrEqual,

	/// `>`.
	Greater,

	/// `>=`.
	GreaterOrEqual,
}
