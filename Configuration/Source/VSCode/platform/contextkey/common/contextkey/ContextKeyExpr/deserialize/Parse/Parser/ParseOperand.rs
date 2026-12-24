//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseOperand: comparison operand

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;

impl Struct {
	/// Comparison operands are string-coerced: quoted strings, bare words,
	/// numbers, and booleans all compare via their string form.
	pub(in super::super) fn ParseOperand(&mut self) -> Result<String, String> {
		match self.Advance() {
			Some(Token::StringLiteral(Text)) => Ok(Text),

			Some(Token::Identifier(Word)) => Ok(Word),

			Some(Token::Number(Number)) => {
				if Number.fract() == 0.0 {
					Ok(format!("{}", Number as i64))
				} else {
					Ok(format!("{}", Number))
				}
			},

			Other => {
				Err(format!(
					"Expected literal after comparison, found {:?}",
					Other
				))
			},
		}
	}
}
