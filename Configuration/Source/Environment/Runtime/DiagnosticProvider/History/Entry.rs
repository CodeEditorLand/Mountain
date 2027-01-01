//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::History::Entry: one recorded diagnostic history entry
//!
//! ## Contract
//!
//! - `HistoryEntryRowType`: one recorded post-update snapshot for an
//!   owner/resource pair: `sequence` (monotonic, starts at 1),
//!   `timestampMillis`, `owner`, `uri`, `markers` (the full marker DTOs after
//!   the update, empty for a clear), `truncated` and `kind` (`"set"` or
//!   `"clear"`). Serialized camelCase.
//!
//! ## Limits
//!
//! - One leaf of `History`; the parent module owns the history contract.

/// One recorded diagnostic snapshot for an owner/resource pair.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryEntryRowType {
	/// Monotonic sequence number assigned when the snapshot was recorded.
	pub Sequence: u64,

	/// Wall-clock time of the record in milliseconds since the Unix epoch.
	pub TimestampMillis: u64,

	/// Owner that reported the update.
	pub Owner: String,

	/// Resource URI whose markers changed.
	pub URI: String,

	/// Post-update markers for the resource (empty for a clear).
	pub Markers: Vec<MarkerDataDTO>,

	/// Whether the reporting batch marked the resource as truncated.
	pub Truncated: bool,

	/// `"set"` for a non-empty snapshot, `"clear"` for an empty one.
	pub Kind: String,
}

use serde::{Deserialize, Serialize};
use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;
