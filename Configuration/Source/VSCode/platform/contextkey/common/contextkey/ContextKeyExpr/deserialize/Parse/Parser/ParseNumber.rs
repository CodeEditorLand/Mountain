//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::ParseNumber: numeric comparison operand

impl ParseParser {

	/// Parses a comparison operand like VS Code's `withFloatOrStr`: the value
	/// is read with `ParseOperand`, then a string whose `parseFloat` prefix is
	/// numeric becomes a number; any other string stays text (and evaluates
	/// to `false`).
	pub(in super::super) fn ParseNumber(
		&mut self,
	) -> Result<CompareOperand, String> {
		let Text = self.ParseOperand()?;

		match crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::JsNumber::ParseFloat(
			&Text,
		) {
			Some(Number) => Ok(CompareOperand::Number(Number)),

			None => Ok(CompareOperand::Text(Text)),
		}
	}
}

use super::{
	super::super::Contract::CompareOperand::ContractCompareOperand as CompareOperand,
	ParseParser,
};
