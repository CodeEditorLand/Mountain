//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::Token: lexical token

/// Lexical token produced by `Parse::Tokenize::Fn`.
#[derive(Clone, Debug, PartialEq)]
pub(in super::super) enum Enum {

	/// Bare word or context key.
	Identifier(String),

	/// Quoted string literal.
	StringLiteral(String),

	/// Regex literal with its case-insensitive flag.
	Regex(String, bool),

	/// Numeric literal.
	Number(f64),

	/// `!`.
	Bang,

	/// `&&`.
	AndAnd,

	/// `||`.
	OrOr,

	/// `==`.
	EqualsEquals,

	/// `!=`.
	NotEquals,

	/// `=~`.
	MatchesOperator,

	/// `<`.
	Less,

	/// `<=`.
	LessOrEqual,

	/// `>`.
	Greater,

	/// `>=`.
	GreaterOrEqual,

	/// `in`.
	In,

	/// `not`.
	NotKeyword,

	/// `(`.
	OpenParen,

	/// `)`.
	CloseParen,
}
