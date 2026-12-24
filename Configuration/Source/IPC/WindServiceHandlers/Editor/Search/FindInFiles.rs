//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search::FindInFiles: find text in files
//!
//! ## Contract
//!
//! - `Fn::Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`:
//!   accepts an object query (query, options, clientId, offset) or the
//!   positional `[pattern, isRegex, isCaseSensitive, isWordMatch, include,
//!   exclude, maxResults]` shape plus optional clientId (slot 8) and offset
//!   (slot 9); include/exclude accept a glob string or array.
//! - `MUST` mint a fresh `search_id`, register a cooperative cancellation flag
//!   and abort handle, bind the cancellation target, spawn the search as an
//!   abortable task and clean up both registrations on completion.
//! - `MUST` return an empty JSON array when the task is aborted by
//!   `search:cancel`.
//! - Refuses `Fn::Fn` ... `Arguments` ... when no pattern or query object is
//!   supplied: `Err("search:findInFiles requires pattern or TextSearchQuery")`
//!   (mechanism: `match` returning `Err`); provider and join errors are
//!   stringified (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not deduplicate results or guarantee ordering.
//! - The object form treats slot 1 as options, slot 2 as clientId and slot 3 as
//!   offset; malformed optional fields are ignored.
//!
//! Implementation detail: `NormalizeGlobArgument::Fn` is a private helper used
//! only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "FindInFiles/NormalizeGlobArgument.rs"]
pub mod NormalizeGlobArgument;

#[path = "FindInFiles/Fn.rs"]
pub mod Fn;
