//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Record: one bounded per-file outcome-ledger row

/// One bounded per-file outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Job the file belonged to (`0` for a stale completion of no live job).
	pub Job: u64,

	/// Session generation the operation was admitted under.
	pub Generation: u64,

	/// Generational key of the settled copy operation.
	pub Op: RequestKey,

	/// Slash-normalized destination relative to `Target/frontend`.
	pub Destination: String,

	/// Source file path.
	pub Source: PathBuf,

	/// How the file settled.
	pub Outcome: File_Outcome_Kind,

	/// Source byte length.
	pub Bytes: u64,

	/// Failure/cancellation detail for non-success rows.
	pub Message: Option<String>,
}

use std::path::PathBuf;

use ::Reactor::RequestSlab::RequestKey;

use crate::Tauri::Asset_Proactor::Vocabulary::File_Outcome_Kind::Enum as File_Outcome_Kind;