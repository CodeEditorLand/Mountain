//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::TextSearchQuery: mirrors VS Code's `ITextSearchQuery` shape (`vs/workbench/services/ search/common/search.ts`)

// Implemented below: regex capture groups, cancellation, include/exclude
// globs, hidden files, symlinks, the max-results cap, context lines, the max
// file size limit, the search timeout, pagination (`offset`) and progressive
// results (`sky://search/progress` batches keyed by the caller's `clientID`).

/// Mirrors VS Code's `ITextSearchQuery` shape (`vs/workbench/services/
/// search/common/search.ts`); sent as slot 0 of the `search:textSearch` call.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesTextSearchQueryRowType {
	/// The user's typed query.
	pub(crate) pattern: String,

	/// `isCaseSensitive` (default `false`); sets the regex's case-insensitive
	/// flag to its inverse.
	#[serde(default)]
	pub(crate) is_case_sensitive: Option<bool>,

	/// `isWordMatch` (default `false`); wraps the pattern in word boundaries
	/// via `RegexMatcherBuilder::word(true)`.
	#[serde(default)]
	pub(crate) is_word_match: Option<bool>,

	/// `isRegExp` (default `false`); when `false`, the pattern is
	/// `regex::escape`'d before compilation.
	#[serde(default)]
	pub(crate) is_reg_exp: Option<bool>,

	/// `isMultiline` (default `false`); toggles `.` matching `\n`.
	#[serde(default)]
	pub(crate) is_multiline: Option<bool>,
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
