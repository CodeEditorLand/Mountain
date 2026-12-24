//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::Advance: consume the next token

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;

impl Struct {
	/// Consumes and returns the next token, if any.
	pub(in super::super) fn Advance(&mut self) -> Option<Token> {
		let Token = self.Tokens.get(self.Position).cloned();

		self.Position += 1;

		Token
	}
}
