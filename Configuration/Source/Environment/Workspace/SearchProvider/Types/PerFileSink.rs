//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::PerFileSink: per-file `Sink` that accumulates matches in `own` and merges them into the shared results once in `finish`

/// Per-file `Sink` that accumulates matches in `own` and merges them into the
/// shared results once in `finish`.
pub(crate) struct TypesPerFileSink {
	/// Path of the file being searched.
	pub(crate) path: PathBuf,

	/// Shared results all per-file sinks merge into.
	pub(crate) results: Arc<Mutex<SearchResults>>,

	/// Cloned per-thread so the sink can re-run the matcher against the
	/// raw line bytes to recover column ranges. `SinkMatch::bytes()`
	/// gives us the matched line but not where in the line the matcher
	/// hit; calling `Matcher::find_at(...)` ourselves is the documented
	/// pattern for recovering that information.
	pub(crate) matcher: RegexMatcher,

	/// Lines seen before the next match, capped at `before_cap`.
	pub(crate) before: Vec<String>,

	/// How many leading context lines one match may carry.
	pub(crate) before_cap: usize,

	/// How many trailing context lines one match may carry.
	pub(crate) after_cap: usize,

	/// How many trailing context lines still belong to the last match.
	pub(crate) after_remaining: usize,

	/// Matches accumulated for this file only. Merged into the shared
	/// results once in `finish`, so a search does not lock the results
	/// mutex and linearly scan them per match.
	pub(crate) own: Vec<TextMatch>,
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
	SearchResults::TypesSearchResultsRow as SearchResults,
	TextMatch::TypesTextMatchRowType as TextMatch,
};
use crate::dev_log;
