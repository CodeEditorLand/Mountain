//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO: one text-document change
//!
//! ## Contract
//!
//! - `New(<Range>, <Text>) -> Result<Struct, String>`: constructs a change;
//!   `Text` may be empty for a deletion.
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

/// A single text change operation, including the range to replace and the new
/// text to insert; part of the collection sent when a document is edited.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DocumentRPCModelContentChangeDTORowType {
	/// The range of text to replace
	pub Range: RPCRangeDTO,

	/// The new text to insert (may be empty deletion)
	pub Text: String,
}

pub mod New;

pub mod IsDeletion;

pub mod IsInsertion;

pub mod IsReplacement;

use serde::Deserialize;

use crate::ApplicationState::DTO::Document::RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO;
