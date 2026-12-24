//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseOr: disjunction

impl Struct {
	/// `orExpr := andExpr ('||' andExpr)*`
	pub(in super::super) fn ParseOr(&mut self) -> Result<WhenExpression, String> {
		let mut Parts = vec![self.ParseAnd()?];

		while self.Peek() == Some(&Token::OrOr) {
			self.Advance();

			Parts.push(self.ParseAnd()?);
		}

		if Parts.len() == 1 {
			Ok(Parts.remove(0))
		} else {
			Ok(WhenExpression::Or(Parts))
		}
	}
}

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;
use super::super::super::Contract::WhenExpression::Enum as WhenExpression;
