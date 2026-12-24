//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::CaptureGroup: leaf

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
/// One matched regex capture group within the preview line.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(in crate::Environment::Workspace::SearchProvider) struct Struct {
	/// 1-based capture group index (group 0 is the whole match and stays in
	/// `columns`).
	pub(in crate::Environment::Workspace::SearchProvider) index:usize,

	/// 0-based UTF-8 character offset where the group starts.
	pub(in crate::Environment::Workspace::SearchProvider) start:u64,

	/// 0-based UTF-8 character offset where the group ends.
	pub(in crate::Environment::Workspace::SearchProvider) end:u64,
}
