//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO::Position: Position

impl DocumentRPCRangeDTORowType {
	/// Creates an empty range at a specific position.
	///
	/// # Errors
	///
	/// Returns the validation error from `New` when the line or column exceeds
	/// 1,000,000.
	pub fn Position(LineNumber: usize, Column: usize) -> Result<Self, String> {
		Self::New(LineNumber, Column, LineNumber, Column)
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::RPCRangeDTO::DocumentRPCRangeDTORowType;
