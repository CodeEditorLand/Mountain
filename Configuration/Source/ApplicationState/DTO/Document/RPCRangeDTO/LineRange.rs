//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO::LineRange: LineRange

impl DocumentRPCRangeDTORowType {
	/// Creates a range covering part of a single line.
	///
	/// # Errors
	///
	/// Returns the validation error from `New` when the line or a column
	/// exceeds 1,000,000, or when the start column is after the end column.
	pub fn LineRange(
		LineNumber: usize,

		StartColumn: usize,

		EndColumn: usize,
	) -> Result<Self, String> {
		Self::New(LineNumber, StartColumn, LineNumber, EndColumn)
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::RPCRangeDTO::DocumentRPCRangeDTORowType;
