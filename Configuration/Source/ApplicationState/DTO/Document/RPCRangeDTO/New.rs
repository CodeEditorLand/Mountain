//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO::New: creates a new validated RPC range, refusing out-of-range or inverted positions

impl DocumentRPCRangeDTORowType {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when a line or column exceeds 1,000,000, the start
	/// line is after the end line, or the start column is after the end column
	/// on one line.
	pub fn New(
		StartLineNumber: usize,

		StartColumn: usize,

		EndLineNumber: usize,

		EndColumn: usize,
	) -> Result<Self, String> {
		// Validate line numbers
		if StartLineNumber > MaxLineNumber || EndLineNumber > MaxLineNumber {
			return Err(format!(
				"Line numbers exceed maximum of {}",
				MaxLineNumber
			));
		}

		// Validate column numbers
		if StartColumn > MaxColumnNumber || EndColumn > MaxColumnNumber {
			return Err(format!(
				"Column numbers exceed maximum of {}",
				MaxColumnNumber
			));
		}

		// Validate position consistency
		if StartLineNumber > EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		// Validate column consistency within same line
		if StartLineNumber == EndLineNumber && StartColumn > EndColumn {
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(Self { EndColumn, EndLineNumber, StartColumn, StartLineNumber })
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::RPCRangeDTO::{
	DocumentRPCRangeDTORowType,
	MaxColumnNumber::Const as MaxColumnNumber,
	MaxLineNumber::Const as MaxLineNumber,
};
