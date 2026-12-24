//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::ColumnRange: leaf

use std::{
	io,
	path::PathBuf,
	sync::{Arc, Mutex},
};
use Common::{Error::Common as Error_Common, Search, Search::Trait as _};
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;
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
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
/// Per-match column range within the preview line.
///
/// `start` and `end` are 0-based UTF-8 character offsets, NOT byte
/// offsets - VS Code's renderer measures columns in code units, so
/// pre-converting bytes→chars here keeps the workbench from
/// mis-highlighting multi-byte UTF-8 lines (the search panel underlines
/// the wrong substring otherwise).
///
/// VS Code's `ISearchRange` is 1-based for line numbers but 0-based
/// for columns; the SkyBridge consumer adds the +1 line offset there.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(in crate::Environment::Workspace::SearchProvider) struct Struct {
	/// 0-based UTF-8 character offset where the match starts.
	pub(in crate::Environment::Workspace::SearchProvider) start:u64,

	/// 0-based UTF-8 character offset where the match ends.
	pub(in crate::Environment::Workspace::SearchProvider) end:u64,
}
