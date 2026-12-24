//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::TextSearchOptions: leaf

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
/// VS Code's `ITextSearchOptions` shape (the second argument to
/// `search:textSearch`). Carries glob patterns for include/exclude
/// filtering and the max results cap.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub(in crate::Environment::Workspace::SearchProvider) struct Struct {
	/// Glob patterns to include (e.g. `"**/*.ts"` or `["**/*.ts"]`). If
	/// absent, all files are searched. VS Code sends a single string or an
	/// array; both forms are accepted via `DeGlobList`.
	#[serde(default, deserialize_with = "DeGlobList")]
	pub(in crate::Environment::Workspace::SearchProvider) include:Option<Vec<String>>,

	/// Glob patterns to exclude (e.g. `"**/node_modules/**"`). Applied on
	/// top of `.gitignore`. Accepts both string and array.
	#[serde(default, deserialize_with = "DeGlobList")]
	pub(in crate::Environment::Workspace::SearchProvider) exclude:Option<Vec<String>>,

	/// Maximum number of file matches to return (VS Code default: 10 000).
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) max_results:Option<usize>,

	/// Files to skip before returning `max_results` (pagination; the walk
	/// stops at `offset + max_results` files).
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) offset:Option<usize>,

	/// Search hidden files/directories (`.`-prefixed). Default `false`.
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) include_hidden:Option<bool>,

	/// Follow symlinks. Default `true`.
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) follow_symlinks:Option<bool>,

	/// Skip files larger than this many bytes; absent means no limit.
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) max_file_size:Option<u64>,

	/// Stop the walk after this many milliseconds; absent means no limit.
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) timeout_ms:Option<u64>,

	/// Context lines shown before a match (`beforeContext`).
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) before_context:Option<usize>,

	/// Context lines shown after a match (`afterContext`).
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) after_context:Option<usize>,

	/// Land-internal: search id injected by the `search:findInFiles`
	/// wire handler so this provider can poll the matching cooperative
	/// cancellation flag in `Feature::SearchCancellationFlags`.
	#[serde(default, rename = "__searchId")]
	pub(in crate::Environment::Workspace::SearchProvider) search_id:Option<u64>,

	/// Land-internal: caller-chosen correlation id echoed on the
	/// `sky://search/progress` events this search emits.
	#[serde(default, rename = "clientId")]
	pub(in crate::Environment::Workspace::SearchProvider) client_id:Option<String>,

	/// Explicit folder roots (`file://` URIs) to search instead of the
	/// main-process workspace folders - the renderer opened a folder via
	/// `?folder=` without syncing it to Mountain.
	#[serde(default)]
	pub(in crate::Environment::Workspace::SearchProvider) folders:Option<Vec<String>>,
}
