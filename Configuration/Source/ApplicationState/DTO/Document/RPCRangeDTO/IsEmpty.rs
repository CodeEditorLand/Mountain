//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO::IsEmpty: IsEmpty

use serde::Deserialize;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct;

impl Struct {
	/// Checks if this is an empty range (start equals end).
	pub fn IsEmpty(&self) -> bool {
		self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn == self.EndColumn
	}
}
