//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::FileMatch: leaf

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

use super::TextMatch::Struct as TextMatch;
/// All matches for one file, keyed by its `file://` URI.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(in crate::Environment::Workspace::SearchProvider) struct Struct {
	/// URI of the matched file.
	pub(in crate::Environment::Workspace::SearchProvider) resource:String,

	/// Matches found in the file.
	pub(in crate::Environment::Workspace::SearchProvider) matches:Vec<TextMatch>,
}
