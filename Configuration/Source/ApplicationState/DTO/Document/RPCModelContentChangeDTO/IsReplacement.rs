//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::IsReplacement: IsReplacement

impl DocumentRPCModelContentChangeDTORowType {

	/// Checks if this is a replacement operation (non-empty range and text).
	pub fn IsReplacement(&self) -> bool {
		!self.Range.IsEmpty() && !self.Text.is_empty()
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::{
	RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType,
	RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
};
