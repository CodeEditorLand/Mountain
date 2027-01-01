//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser: recursive-descent parser over a tokenized when clause
//!
//! ## Contract
//!
//! - `ParseParser`: token stream and next-token position.
//! - `Peek`, `Advance`, `ParseOr`, `ParseAnd`, `ParseUnary`, `ParsePrimary`,
//!   `ParseOperand`, `ParseNumber`: single-method impls in child modules.

/// Recursive-descent parser over a tokenized when clause.
pub(super) struct ParseParser {
	/// Token stream.
	pub(super) Tokens: Vec<Token>,

	/// Index of the next token to consume.
	pub(super) Position: usize,
}

#[path = "Parser/Advance.rs"]
pub mod Advance;

#[path = "Parser/ParseAnd.rs"]
pub mod ParseAnd;

#[path = "Parser/ParseNumber.rs"]
pub mod ParseNumber;

#[path = "Parser/ParseOperand.rs"]
pub mod ParseOperand;

#[path = "Parser/ParseOr.rs"]
pub mod ParseOr;

#[path = "Parser/ParsePrimary.rs"]
pub mod ParsePrimary;

#[path = "Parser/ParseUnary.rs"]
pub mod ParseUnary;

#[path = "Parser/Peek.rs"]
pub mod Peek;

use super::super::Contract::Token::ContractTokenEnum as Token;
