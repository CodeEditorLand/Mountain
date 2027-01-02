//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::TextMatch: one matching line with its preview, line number, column ranges and optional context lines

/// One matching line with its preview, line number, column ranges and
/// optional context lines.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesTextMatchRowType {
	/// Matching line text, trimmed of its newline and capped at 512 bytes.
	pub(crate) preview: String,

	/// 1-based line number (grep-searcher emits 1-based when
	/// `line_number(true)` is configured on the SearcherBuilder).
	pub(crate) line_number: u64,

	/// Per-line ranges where the matcher actually matched. A single
	/// line can contain multiple matches (e.g. `test test test`); each
	/// gets its own range. Empty when match-position lookup failed -
	/// in that case the renderer falls back to highlighting the whole
	/// line.
	pub(crate) columns: Vec<ColumnRange>,

	/// Capture groups of the regex matches on this line, in match order; empty
	/// when the pattern has no capturing groups or they did not participate.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub(crate) captures: Vec<CaptureGroup>,

	/// Context lines before the match, in file order; empty unless the
	/// query asked for `beforeContext`.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub(crate) context_before: Vec<String>,

	/// Context lines after the match, in file order; empty unless the
	/// query asked for `afterContext`.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub(crate) context_after: Vec<String>,
}

use std::{
	io,
	path::PathBuf,
	sync::{Arc, Mutex},
};

use Common::{
	Error::Common as Error_Common,
	Search,
	Search::WorkbenchSearch as _,
};
use async_trait::async_trait;
use globset::{Glob, GlobMatcher};
use grep_matcher::{Captures as _, Matcher};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{
	Searcher,
	SearcherBuilder,
	Sink,
	SinkContext,
	SinkFinish,
	SinkMatch,
};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Emitter;

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	CaptureGroup::TypesCaptureGroupRowType as CaptureGroup,
	ColumnRange::TypesColumnRangeRowType as ColumnRange,
};
use crate::dev_log;
