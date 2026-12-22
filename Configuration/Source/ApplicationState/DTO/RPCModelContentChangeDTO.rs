//! # LibraryMountain::ApplicationState::DTO::RPCModelContentChangeDTO: one text-document change
//!
//! ## Contract
//!
//! - `New(<Range>, <Text>) -> Result<RPCModelContentChangeDTO, String>`:
//!   constructs a change; `Text` may be empty for a deletion.
//! - `IsDeletion() -> bool`: true when `Text` is empty.
//! - `IsInsertion() -> bool`: true when `Range` is empty and `Text` is
//!   non-empty.
//! - `IsReplacement() -> bool`: true when `Range` is non-empty and `Text` is
//!   non-empty.
//! - `MUST` deserialise camelCase `range` and `text` fields.
//!
//! ## Limits
//!
//! - Deserialise-only: the type does not implement `Serialize`.
//! - `New` never returns `Err`; its `Result` return is retained for callers.

use serde::Deserialize;

use super::RPCRangeDTO::RPCRangeDTO;

/// A single text change operation, including the range to replace and the new
/// text to insert; part of the collection sent when a document is edited.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RPCModelContentChangeDTO {

	/// The range of text to replace
	pub Range:RPCRangeDTO,

	/// The new text to insert (may be empty deletion)
	pub Text:String,
}

impl RPCModelContentChangeDTO {

	/// Creates a new `RPCModelContentChangeDTO`; `Text` may be empty for a
	/// deletion.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` return is kept for callers.
	pub fn New(Range:RPCRangeDTO, Text:String) -> Result<Self, String> {
		// Text is allowed to be empty (for deletion operations)
		Ok(Self { Range, Text })
	}

	/// Checks if this is a deletion operation (empty text).
	pub fn IsDeletion(&self) -> bool { self.Text.is_empty() }

	/// Checks if this is an insertion operation (empty range).
	pub fn IsInsertion(&self) -> bool {
		self.Range.IsEmpty() && !self.Text.is_empty()
	}

	/// Checks if this is a replacement operation (non-empty range and text).
	pub fn IsReplacement(&self) -> bool {
		!self.Range.IsEmpty() && !self.Text.is_empty()
	}
}
