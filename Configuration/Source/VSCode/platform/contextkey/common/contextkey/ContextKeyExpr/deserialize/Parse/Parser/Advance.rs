//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::Advance: consume the next token

impl Struct {
	/// Consumes and returns the next token, if any.
	pub(in super::super) fn Advance(&mut self) -> Option<Token> {
		let Token = self.Tokens.get(self.Position).cloned();

		self.Position += 1;

		Token
	}
}

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;
