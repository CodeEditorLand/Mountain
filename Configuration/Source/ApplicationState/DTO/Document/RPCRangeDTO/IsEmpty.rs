//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO::IsEmpty: IsEmpty

impl DocumentRPCRangeDTORowType {

	/// Checks if this is an empty range (start equals end).
	pub fn IsEmpty(&self) -> bool {
		self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn == self.EndColumn
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::RPCRangeDTO::DocumentRPCRangeDTORowType;
