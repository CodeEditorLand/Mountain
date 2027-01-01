//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseAnd: conjunction

impl ParseParser {

	/// `andExpr := unary ('&&' unary)*`
	pub(in super::super) fn ParseAnd(
		&mut self,
	) -> Result<WhenExpression, String> {
		let mut Parts = vec![self.ParseUnary()?];

		while self.Peek() == Some(&Token::AndAnd) {
			self.Advance();

			Parts.push(self.ParseUnary()?);
		}

		if Parts.len() == 1 {
			Ok(Parts.remove(0))
		} else {
			Ok(WhenExpression::And(Parts))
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
