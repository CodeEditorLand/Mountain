//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::IsInsertion: IsInsertion

use serde::Deserialize;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct as RPCRangeDTO;
use crate::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct;

impl Struct {
	/// Checks if this is an insertion operation (empty range).
	pub fn IsInsertion(&self) -> bool {
		self.Range.IsEmpty() && !self.Text.is_empty()
	}
}
