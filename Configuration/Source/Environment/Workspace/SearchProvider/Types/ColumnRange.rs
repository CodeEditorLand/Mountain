//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::ColumnRange: per-match column range within the preview line

/// Per-match column range within the preview line.
///
/// `start` and `end` are 0-based UTF-16 code-unit offsets measured over
/// the serialized `preview` string - the same unit VS Code's renderer
/// uses for `ISearchRange` columns. Pre-converting bytes to UTF-16 code
/// units in the sink keeps the workbench from mis-highlighting multi-byte
/// UTF-8 and non-BMP (surrogate-pair) lines: one BMP character counts as
/// one code unit, one non-BMP character as two.
///
/// VS Code's `ISearchRange` is 1-based for line numbers but 0-based
/// for columns; the SkyBridge consumer adds the +1 line offset there.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesColumnRangeRowType {
	/// 0-based UTF-8 character offset where the match starts.
	pub(crate) start: u64,

	/// 0-based UTF-8 character offset where the match ends.
	pub(crate) end: u64,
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

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
