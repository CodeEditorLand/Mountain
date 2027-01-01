//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::IsDeletion: IsDeletion

impl DocumentRPCModelContentChangeDTORowType {

	/// Checks if this is a deletion operation (empty text).
	pub fn IsDeletion(&self) -> bool { self.Text.is_empty() }
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::{
	RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType,
	RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
};
