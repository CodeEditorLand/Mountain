//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseUnary: negation or primary

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;
use super::super::super::Contract::WhenExpression::Enum as WhenExpression;

impl Struct {
	/// `unary := '!' unary | primary`
	pub(in super::super) fn ParseUnary(&mut self) -> Result<WhenExpression, String> {
		if self.Peek() == Some(&Token::Bang) {
			self.Advance();

			return Ok(WhenExpression::Not(Box::new(self.ParseUnary()?)));
		}

		self.ParsePrimary()
	}
}
