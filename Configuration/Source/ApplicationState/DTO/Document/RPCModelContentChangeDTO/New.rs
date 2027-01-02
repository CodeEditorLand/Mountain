//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::New: creates a new RPC model content change; `Text` may be empty for a deletion

impl DocumentRPCModelContentChangeDTORowType {
	/// Creates a new `Struct`; `Text` may be empty for a
	/// deletion.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` return is kept for callers.
	pub fn New(Range: RPCRangeDTO, Text: String) -> Result<Self, String> {
		// Text is allowed to be empty (for deletion operations)
		Ok(Self { Range, Text })
	}
}

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::{
	RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType,
	RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
};
