//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseOr: disjunction

impl ParseParser {

	/// `orExpr := andExpr ('||' andExpr)*`
	pub(in super::super) fn ParseOr(
		&mut self,
	) -> Result<WhenExpression, String> {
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

use super::{
	super::super::Contract::{
		Token::ContractTokenEnum as Token,
		WhenExpression::ContractWhenExpression as WhenExpression,
	},
	ParseParser,
};
