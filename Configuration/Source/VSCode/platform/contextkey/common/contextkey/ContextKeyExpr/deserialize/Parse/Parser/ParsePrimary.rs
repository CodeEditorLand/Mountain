//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParsePrimary: primary expression

use super::Struct;
use super::super::super::Contract::CompareOperator::Enum as CompareOperator;
use super::super::super::Contract::Token::Enum as Token;
use super::super::super::Contract::WhenExpression::Enum as WhenExpression;

impl Struct {
	/// `primary := '(' orExpr ')' | 'true' | 'false' | key (operator operand)?`
	pub(in super::super) fn ParsePrimary(&mut self) -> Result<WhenExpression, String> {
		match self.Advance() {
			Some(Token::OpenParen) => {
				let Inner = self.ParseOr()?;

				if self.Advance() != Some(Token::CloseParen) {
					return Err("Expected ')' in when clause".to_string());
				}

				Ok(Inner)
			},

			Some(Token::Identifier(Key)) => {
				match Key.as_str() {
					"true" => return Ok(WhenExpression::True),

					"false" => return Ok(WhenExpression::False),

					_ => {},
				}

				match self.Peek() {
					Some(Token::EqualsEquals) => {
						self.Advance();

						Ok(WhenExpression::Equals(Key, self.ParseOperand()?))
					},

					Some(Token::NotEquals) => {
						self.Advance();

						Ok(WhenExpression::NotEquals(Key, self.ParseOperand()?))
					},

					Some(Token::MatchesOperator) => {
						self.Advance();

						match self.Advance() {
							Some(Token::Regex(Pattern, CaseInsensitive)) => {
								Ok(WhenExpression::Matches(
									Key,
									Pattern,
									CaseInsensitive,
								))
							},

							Some(Token::StringLiteral(Pattern)) => {
								Ok(WhenExpression::Matches(Key, Pattern, false))
							},

							_ => {
								Err("Expected regex after '=~' in when clause"
									.to_string())
							},
						}
					},

					Some(Token::Less) => {
						self.Advance();

						Ok(WhenExpression::Compare(
							Key,
							CompareOperator::Less,
							self.ParseNumber()?,
						))
					},

					Some(Token::LessOrEqual) => {
						self.Advance();

						Ok(WhenExpression::Compare(
							Key,
							CompareOperator::LessOrEqual,
							self.ParseNumber()?,
						))
					},

					Some(Token::Greater) => {
						self.Advance();

						Ok(WhenExpression::Compare(
							Key,
							CompareOperator::Greater,
							self.ParseNumber()?,
						))
					},

					Some(Token::GreaterOrEqual) => {
						self.Advance();

						Ok(WhenExpression::Compare(
							Key,
							CompareOperator::GreaterOrEqual,
							self.ParseNumber()?,
						))
					},

					Some(Token::In) => {
						self.Advance();

						match self.Advance() {
							Some(Token::Identifier(ListKey)) => {
								Ok(WhenExpression::In(Key, ListKey, false))
							},

							_ => {
								Err("Expected context key after 'in' in when \
								     clause"
									.to_string())
							},
						}
					},

					Some(Token::NotKeyword) => {
						self.Advance();

						if self.Advance() != Some(Token::In) {
							return Err("Expected 'in' after 'not' in when \
							            clause"
								.to_string());
						}

						match self.Advance() {
							Some(Token::Identifier(ListKey)) => {
								Ok(WhenExpression::In(Key, ListKey, true))
							},

							_ => {
								Err("Expected context key after 'not in' in \
								     when clause"
									.to_string())
							},
						}
					},

					_ => Ok(WhenExpression::Defined(Key)),
				}
			},

			Other => {
				Err(format!("Unexpected token {:?} in when clause", Other))
			},
		}
	}
}
