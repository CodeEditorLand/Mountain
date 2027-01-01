//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::IsInsertion: IsInsertion

impl DocumentRPCModelContentChangeDTORowType {

	/// Checks if this is an insertion operation (empty range).
	pub fn IsInsertion(&self) -> bool {
		self.Range.IsEmpty() && !self.Text.is_empty()
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::{
	RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType,
	RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
};
