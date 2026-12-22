//! # LibraryMountain::ApplicationState::DTO::RPCRangeDTO: line/column range
//!
//! ## Contract
//!
//! - `New(<StartLineNumber>, <StartColumn>, <EndLineNumber>, <EndColumn>) ->
//!   Result<RPCRangeDTO, String>`: validates and builds a 0-based range.
//! - `IsEmpty() -> bool`: true when start equals end.
//! - `Position(<LineNumber>, <Column>) -> Result<RPCRangeDTO, String>` and
//!   `LineRange(<LineNumber>, <StartColumn>, <EndColumn>) ->
//!   Result<RPCRangeDTO, String>`: build empty-point and single-line ranges
//!   through `New`.
//! - `MUST` deserialise camelCase `startLineNumber`, `startColumn`,
//!   `endLineNumber` and `endColumn`.
//! - Refuses line or column values over 1,000,000, a start line after the end
//!   line, and a start column after the end column on one line (mechanism:
//!   `Result` with `String`).
//!
//! ## Limits
//!
//! - Deserialise-only: the type does not implement `Serialize`.

use serde::Deserialize;

/// Maximum line number to prevent invalid ranges
const MaxLineNumber:usize = 1_000_000;

/// Maximum column number to prevent invalid ranges
const MaxColumnNumber:usize = 1_000_000;

/// A line and column-based range in a text document, compatible with VS Code
/// LSP position/range definitions.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RPCRangeDTO {

	/// Start line number (0-based)
	pub StartLineNumber:usize,

	/// Start column number (0-based)
	pub StartColumn:usize,

	/// End line number (0-based)
	pub EndLineNumber:usize,

	/// End column number (0-based)
	pub EndColumn:usize,
}

impl RPCRangeDTO {

	/// Creates a new `RPCRangeDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when a line or column exceeds 1,000,000, the start
	/// line is after the end line, or the start column is after the end column
	/// on one line.
	pub fn New(
		StartLineNumber:usize,

		StartColumn:usize,

		EndLineNumber:usize,

		EndColumn:usize,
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

	/// Checks if this is an empty range (start equals end).
	pub fn IsEmpty(&self) -> bool {
		self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn == self.EndColumn
	}

	/// Creates an empty range at a specific position.
	///
	/// # Errors
	///
	/// Returns the validation error from `New` when the line or column exceeds
	/// 1,000,000.
	pub fn Position(LineNumber:usize, Column:usize) -> Result<Self, String> {
		Self::New(LineNumber, Column, LineNumber, Column)
	}

	/// Creates a range covering part of a single line.
	///
	/// # Errors
	///
	/// Returns the validation error from `New` when the line or a column
	/// exceeds 1,000,000, or when the start column is after the end column.
	pub fn LineRange(
		LineNumber:usize,

		StartColumn:usize,

		EndColumn:usize,
	) -> Result<Self, String> {
		Self::New(LineNumber, StartColumn, LineNumber, EndColumn)
	}
}
