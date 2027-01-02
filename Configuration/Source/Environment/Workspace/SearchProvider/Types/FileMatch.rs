//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::FileMatch: all matches for one file, keyed by its `file://` URI

/// All matches for one file, keyed by its `file://` URI.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesFileMatchRowType {
	/// URI of the matched file.
	pub(crate) resource: String,

	/// Matches found in the file.
	pub(crate) matches: Vec<TextMatch>,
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
	TextMatch::TypesTextMatchRowType as TextMatch,
};
use crate::dev_log;
