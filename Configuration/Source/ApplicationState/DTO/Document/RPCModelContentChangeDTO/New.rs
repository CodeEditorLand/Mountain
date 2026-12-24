//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::New: New

impl Struct {
	/// Creates a new `Struct`; `Text` may be empty for a
	/// deletion.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` return is kept for callers.
	pub fn New(Range:RPCRangeDTO, Text:String) -> Result<Self, String> {
		// Text is allowed to be empty (for deletion operations)
		Ok(Self { Range, Text })
	}
}

use serde::Deserialize;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct as RPCRangeDTO;
use crate::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct;
