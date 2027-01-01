//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::Token: lexical token

/// Lexical token produced by `Parse::Tokenize::Fn`.
#[derive(Clone, Debug, PartialEq)]
pub(in super::super) enum ContractTokenEnum {

	/// Bare word or context key.
	Identifier(String),

	/// Single-quoted string literal (lexeme without the quotes).
	StringLiteral(String),

	/// Regex literal with its normalized flags (subset of `i`, `m`, `s`).
	Regex(String, String),

	/// Numeric literal with its raw source text (VS Code keeps values as
	/// strings and coerces only when needed).
	Number(String),

	/// `!`.
	Bang,

	/// `&&`.
	AndAnd,

	/// `||`.
	OrOr,

	/// `==` or `===`.
	EqualsEquals,

	/// `!=` or `!==`.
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
