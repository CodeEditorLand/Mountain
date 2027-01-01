//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse: parse a when clause
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<Contract::WhenExpression::Enum, String>`: parses a
//!   when-clause string with the precedence and operators in the parent module
//!   contract, then returns it normalized by `Normalize::Fn` exactly like VS
//!   Code's `ContextKeyExpr.deserialize` (constants folded, `And`/`Or`
//!   flattened/sorted/deduplicated, `Or` distributed out of `And`, `Not` pushed
//!   to leaves).
//! - `Tokenize::Fn(<Source>) -> Result<Vec<Contract::Token::ContractTokenEnum>,
//!   String>`: tokenizes the clause; regex literals are only valid after `=~`.
//! - `Parser::ParseParser`: recursive-descent parser over the token stream; its
//!   methods live under `Parser`.
//! - Refuses malformed input with `Err(String)`.
//!
//! ## Limits
//!
//! - Nothing at this level beyond the entry point; the children own the
//!   tokenizer and the parser methods.

/// Parse a when-clause string into its expression tree.
pub(crate) fn Fn(Source: &str) -> Result<WhenExpression, String> {
	let Trimmed = Source.trim();

	if Trimmed.is_empty() {
		return Ok(WhenExpression::True);
	}

	let mut Machine =
		Parser::ParseParser { Position: 0, Tokens: Tokenize::Fn(Trimmed)? };

	let Expression = Machine.ParseOr()?;

	if Machine.Position != Machine.Tokens.len() {
		return Err(format!(
			"Trailing tokens after expression in when clause '{}'",
			Trimmed
		));
	}

	Ok(super::Normalize::Fn(Expression))
}

/// Recursive-descent parser.
#[path = "Parse/Parser.rs"]
pub mod Parser;

/// Tokenizer.
#[path = "Parse/Tokenize.rs"]
pub mod Tokenize;

use super::Contract::WhenExpression::ContractWhenExpression as WhenExpression;
