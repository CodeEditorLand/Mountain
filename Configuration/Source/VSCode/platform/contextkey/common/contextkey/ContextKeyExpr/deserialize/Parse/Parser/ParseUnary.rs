//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseUnary: negation or primary

impl ParseParser {

	/// `term := '!' (KEY | true | false | '(' expression ')') | primary`
	///
	/// Mirrors VS Code's `Parser._term`: `!` binds only to a key, a boolean
	/// constant or a parenthesized expression - `!a == b` is a syntax error
	/// because the comparison stays unconsumed.
	pub(in super::super) fn ParseUnary(
		&mut self,
	) -> Result<WhenExpression, String> {
		if self.Peek() == Some(&Token::Bang) {
			self.Advance();

			return match self.Peek().cloned() {
				Some(Token::Identifier(Key)) => {
					self.Advance();

					match Key.as_str() {
						"true" => Ok(WhenExpression::False),

						"false" => Ok(WhenExpression::True),

						_ => {
							Ok(WhenExpression::Not(Box::new(
								WhenExpression::Defined(Key),
							)))
						},
					}
				},

				Some(Token::OpenParen) => {
					self.Advance();

					let Inner = self.ParseOr()?;

					if self.Advance() != Some(Token::CloseParen) {
						return Err("Expected ')' in when clause".to_string());
					}

					Ok(WhenExpression::Not(Box::new(Inner)))
				},

				Other => {
					Err(format!(
						"Unexpected token {:?} after '!' in when clause",

						Other
					))
				},
			};
		}

		self.ParsePrimary()
	}
}

use super::{
	super::super::Contract::{
		Token::ContractTokenEnum as Token,
		WhenExpression::ContractWhenExpression as WhenExpression,
	},
	ParseParser,
};
