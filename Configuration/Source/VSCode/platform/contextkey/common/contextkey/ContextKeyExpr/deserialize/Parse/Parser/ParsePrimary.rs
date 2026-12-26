//! # LibraryMountain::VSCode::platform/contextkey/common/contextkey/ContextKeyExpr::deserialize::Parse::Parser::ParsePrimary: primary expression

impl Struct {
	/// `primary := '(' orExpr ')' | 'true' | 'false' | key (operator operand)?`
	///
	/// Mirrors VS Code's `Parser._primary`: unquoted `key == true` /
	/// `key != false` normalize to the bare key and `key == false` /
	/// `key != true` to its negation (quoted `'true'`/`'false'` stay literal
	/// equality); `=~` accepts a regex literal or a single-quoted
	/// `/pattern/flags` string; comparisons and `in`/`not in` read their
	/// right-hand side with `ParseOperand`.
	pub(in super::super) fn ParsePrimary(
		&mut self,
	) -> Result<WhenExpression, String> {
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

						let Operand = self.ParseOperand()?;

						let Quoted = self.LastWasQuoted();

						if !Quoted {
							match Operand.as_str() {
								"true" => {
									return Ok(WhenExpression::Defined(Key));
								},

								"false" => {
									return Ok(WhenExpression::Not(Box::new(
										WhenExpression::Defined(Key),
									)));
								},

								_ => {},
							}
						}

						Ok(WhenExpression::Equals(Key, Operand))
					},

					Some(Token::NotEquals) => {
						self.Advance();

						let Operand = self.ParseOperand()?;

						let Quoted = self.LastWasQuoted();

						if !Quoted {
							match Operand.as_str() {
								"true" => {
									return Ok(WhenExpression::Not(Box::new(
										WhenExpression::Defined(Key),
									)));
								},

								"false" => {
									return Ok(WhenExpression::Defined(Key));
								},

								_ => {},
							}
						}

						Ok(WhenExpression::NotEquals(Key, Operand))
					},

					Some(Token::MatchesOperator) => {
						self.Advance();

						match self.Advance() {
							Some(Token::Regex(Pattern, Flags)) => {
								Ok(WhenExpression::Matches(Key, Pattern, Flags))
							},

							Some(Token::StringLiteral(Serialized)) => {
								let Start = Serialized.find('/');

								let End = Serialized.rfind('/');

								match (Start, End) {
									(Some(Start), Some(End)) if Start < End => {
										let Pattern = Serialized
											[Start + 1..End]
											.to_string();

										let Flags = if Serialized[End + 1..]
											.starts_with('i')
										{
											"i".to_string()
										} else {
											String::new()
										};

										Ok(WhenExpression::Matches(
											Key, Pattern, Flags,
										))
									},

									_ => {
										Err("Expected regex after '=~' \
										     in when clause"
											.to_string())
									},
								}
							},

							_ => {
								Err("Expected regex after '=~' in when \
								     clause"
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

						let ListKey = self.ParseOperand()?;

						Ok(WhenExpression::In(Key, ListKey, false))
					},

					Some(Token::NotKeyword) => {
						self.Advance();

						if self.Advance() != Some(Token::In) {
							return Err("Expected 'in' after 'not' in when \
							            clause"
								.to_string());
						}

						let ListKey = self.ParseOperand()?;

						Ok(WhenExpression::In(Key, ListKey, true))
					},

					_ => Ok(WhenExpression::Defined(Key)),
				}
			},

			Other => {
				Err(format!("Unexpected token {:?} in when clause", Other))
			},
		}
	}

	/// Whether the token just consumed by `ParseOperand` was a single-quoted
	/// string (VS Code's `_previous().type === TokenType.QuotedStr`).
	fn LastWasQuoted(&self) -> bool {
		self.Position
			.checked_sub(1)
			.and_then(|Index| self.Tokens.get(Index))
			.is_some_and(|Token| matches!(Token, Token::StringLiteral(_)))
	}
}

use super::{
	super::super::Contract::{
		CompareOperator::Enum as CompareOperator,
		Token::Enum as Token,
		WhenExpression::Enum as WhenExpression,
	},
	Struct,
};
