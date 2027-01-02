//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::File_Outcome_Kind: closed per-file outcome vocabulary

/// Closed per-file outcome vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The file was written from its source.
	Copied,

	/// The destination already matched size and modified time.
	Skipped_Unchanged,

	/// The copy failed; `Message` names the source, destination and error.
	Failed,

	/// The in-flight copy was cancelled.
	Cancelled,

	/// The in-flight copy exceeded `Options::Timeout`.
	Timed_Out,

	/// The in-flight copy was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for a file operation no longer live.
	Stale,

	/// The file was planned but never dispatched because its job stopped
	/// early (counted in `Counters::Files_Abandoned` / `Report::Abandoned`).
	Abandoned,
}
