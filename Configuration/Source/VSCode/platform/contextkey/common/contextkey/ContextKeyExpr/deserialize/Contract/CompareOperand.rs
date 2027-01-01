//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperand: relational comparison operand

/// Right-hand operand of `<`, `<=`, `>` or `>=`.
///
/// VS Code's `withFloatOrStr` turns a numeric-looking string into a number and
/// keeps any other string verbatim (such a comparison always evaluates to
/// `false` but still serializes and negates with its original text).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ContractCompareOperand {

	/// Numeric operand (`parseFloat` succeeded).
	Number(f64),

	/// Non-numeric string operand (comparison always evaluates to `false`).
	Text(String),
}
