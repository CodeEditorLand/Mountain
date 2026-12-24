//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::SearchResults: leaf

/// Shared result set the per-file sinks merge into.
///
/// `Files` keeps merge-completion order so the progressive
/// `sky://search/progress` batches only ever append; `Index` maps each
/// `resource` URI to its slot in `Files`, turning the per-file merge from a
/// linear scan over every file already found into one tree lookup. Slots
/// never move because `Files` only grows during a search.
#[derive(Default)]
pub(crate) struct Struct {
	/// Matched files in merge-completion order.
	pub(crate) Files:Vec<FileMatch>,

	/// `resource` URI to slot in `Files`.
	pub(crate) Index:BBTreeMap<String, usize>,
}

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

use super::FileMatch::Struct as FileMatch;
