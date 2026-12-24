//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::Peek: peek the next token

impl Struct {
	/// Returns the next token without consuming it.
	pub(in super::super) fn Peek(&self) -> Option<&Token> { self.Tokens.get(self.Position) }
}

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;
