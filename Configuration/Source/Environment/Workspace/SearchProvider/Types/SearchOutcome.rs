//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::SearchOutcome: engine-emitted page state
//!
//! ## Contract
//!
//! - `TypesSearchOutcomeRow`: the engine's own report of a text search call:
//!   `files` is the requested page (`offset` applied, ascending `resource`
//!   order), `limit_hit` is true when the engine stopped collecting because it
//!   filled the requested page or the walk hit its deadline, and `messages`
//!   carries the user-visible reason, so the boundary only marshals `{ files,
//!   limitHit, messages }` and never re-derives `limitHit` from the returned
//!   file count.
//! - `Of(Files, LimitHit, Messages)` builds the outcome from the final page and
//!   the engine-side limit state.
//! - `Cancelled()` returns the cancelled empty outcome: `files: []`, `limitHit:
//!   false`, `messages: []`.
//!
//! ## Limits
//!
//! - `limitHit` is engine-side only: a cancelled search reports `false`; a
//!   timeout reports `true` with the timeout message because the returned page
//!   is a bounded subset.

use serde::Serialize;

use super::FileMatch::TypesFileMatchRowType as FileMatch;

/// Engine-emitted outcome of one text search call.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesSearchOutcomeRow {
	/// The requested page of matched files.
	pub(crate) files: Vec<FileMatch>,

	/// True when the engine stopped at its page capacity or deadline.
	pub(crate) limit_hit: bool,

	/// User-visible reasons emitted by the engine (timeout message, ...).
	pub(crate) messages: Vec<String>,
}

impl TypesSearchOutcomeRow {
	/// Build the outcome from the final page and the engine-side limit state.
	pub(crate) fn Of(
		Files: Vec<FileMatch>,

		LimitHit: bool,

		Messages: Vec<String>,
	) -> Self {
		Self { files: Files, limit_hit: LimitHit, messages: Messages }
	}

	/// Outcome for a search that stopped before producing a page.
	pub(crate) fn Cancelled() -> Self {
		Self { files: Vec::new(), limit_hit: false, messages: Vec::new() }
	}
}
