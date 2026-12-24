//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseNumber: numeric comparison operand

use super::Struct;
use super::super::super::Contract::Token::Enum as Token;

impl Struct {
	/// Parses a numeric comparison operand.
	pub(in super::super) fn ParseNumber(&mut self) -> Result<f64, String> {
		match self.Advance() {
			Some(Token::Number(Number)) => Ok(Number),

			Some(Token::StringLiteral(Text))
			| Some(Token::Identifier(Text)) => {
				Text.parse::<f64>().map_err(|_| {
					format!("Expected number, found '{}' in when clause", Text)
				})
			},

			Other => {
				Err(format!(
					"Expected number after comparison, found {:?}",
					Other
				))
			},
		}
	}
}
