//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff: document diff helpers
//!
//! ## Contract
//!
//! - `DocumentDiffChange::Fn(&[String], &[String], usize, usize, usize, usize)
//!   -> Value`: builds one `IDocumentDiffLineChangeDTO`-shaped change with
//!   UTF-16 inner changes.
//! - `DocumentDiffLcs::Fn(&[String], &[String], usize, Option<Instant>) ->
//!   Option<Vec<(usize, usize)>>`: matches line indices with a bounded LCS
//!   table, or returns `None` when the table or deadline would be exceeded.
//! - `DocumentDiffChanges::Fn(&[String], &[String], &[(usize, usize)]) ->
//!   Vec<Value>`: turns matched line pairs into one change per hunk.
//! - `DocumentDiffCoarse::Fn(&[String], &[String]) -> Vec<Value>`: coarse
//!   fallback with one change block and the common prefix/suffix removed.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// One document-diff change.
#[path = "DocumentDiff/DocumentDiffChange.rs"]
pub mod DocumentDiffChange;

/// Bounded line LCS matcher.
#[path = "DocumentDiff/DocumentDiffLcs.rs"]
pub mod DocumentDiffLcs;

/// Hunk changes from line pairs.
#[path = "DocumentDiff/DocumentDiffChanges.rs"]
pub mod DocumentDiffChanges;

/// Coarse prefix/suffix diff.
#[path = "DocumentDiff/DocumentDiffCoarse.rs"]
pub mod DocumentDiffCoarse;
