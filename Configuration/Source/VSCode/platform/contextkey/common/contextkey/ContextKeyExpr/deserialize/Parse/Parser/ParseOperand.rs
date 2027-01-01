//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseOperand: comparison operand

impl ParseParser {
	/// Reads one value like VS Code's `Parser._value`: a bare word, a
	/// single-quoted string, a numeric token or `in`; any other next token
	/// yields the empty string without being consumed (this allows
	/// `foo == ` used by existing extensions).
	pub(in super::super) fn ParseOperand(&mut self) -> Result<String, String> {
		match self.Peek().cloned() {
			Some(Token::StringLiteral(Text))
			| Some(Token::Identifier(Text))
			| Some(Token::Number(Text)) => {
				self.Advance();

				Ok(Text)
			},

			Some(Token::In) => {
				self.Advance();

				Ok("in".to_string())
			},

			_ => Ok(String::new()),
		}
	}
}

use super::{
	super::super::Contract::Token::ContractTokenEnum as Token,
	ParseParser,
};
