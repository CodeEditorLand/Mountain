//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser: recursive-descent parser over a tokenized when clause
//!
//! ## Contract
//!
//! - `Struct`: token stream and next-token position.
//! - `Peek`, `Advance`, `ParseOr`, `ParseAnd`, `ParseUnary`, `ParsePrimary`,
//!   `ParseOperand`, `ParseNumber`: single-method impls in child modules.

use super::super::Contract::Token::Enum as Token;

/// Recursive-descent parser over a tokenized when clause.
pub(super) struct Struct {
	/// Token stream.
	pub(super) Tokens:Vec<Token>,

	/// Index of the next token to consume.
	pub(super) Position:usize,
}

pub mod Advance;
pub mod ParseAnd;
pub mod ParseNumber;
pub mod ParseOperand;
pub mod ParseOr;
pub mod ParsePrimary;
pub mod ParseUnary;
pub mod Peek;
