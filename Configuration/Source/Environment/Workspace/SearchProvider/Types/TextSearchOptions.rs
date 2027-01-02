//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::TextSearchOptions: VS Code's `ITextSearchOptions` shape (the second argument to `search:textSearch`)

/// VS Code's `ITextSearchOptions` shape (the second argument to
/// `search:textSearch`). Carries glob patterns for include/exclude
/// filtering and the max results cap.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesTextSearchOptionsRowType {
	/// Glob patterns to include (e.g. `"**/*.ts"` or `["**/*.ts"]`). If
	/// absent, all files are searched. VS Code sends a single string or an
	/// array; both forms are accepted via `DeGlobList`.
	#[serde(default, deserialize_with = "DeGlobList")]
	pub(crate) include: Option<Vec<String>>,

	/// Glob patterns to exclude (e.g. `"**/node_modules/**"`). Applied on
	/// top of `.gitignore`. Accepts both string and array.
	#[serde(default, deserialize_with = "DeGlobList")]
	pub(crate) exclude: Option<Vec<String>>,

	/// Maximum number of file matches to return (VS Code default: 10 000).
	#[serde(default)]
	pub(crate) max_results: Option<usize>,

	/// Files to skip before returning `max_results` (pagination; the walk
	/// stops at `offset + max_results` files).
	#[serde(default)]
	pub(crate) offset: Option<usize>,

	/// Search hidden files/directories (`.`-prefixed). Default `false`.
	#[serde(default)]
	pub(crate) include_hidden: Option<bool>,

	/// Follow symlinks. Default `true`.
	#[serde(default)]
	pub(crate) follow_symlinks: Option<bool>,

	/// Honour `.gitignore` / `.ignore` files (`useIgnoreFiles`; VS Code
	/// default `true`).
	#[serde(default)]
	pub(crate) use_ignore_files: Option<bool>,

	/// Honour the user's global gitignore (`useGlobalIgnoreFiles`; VS Code
	/// default `false`).
	#[serde(default)]
	pub(crate) use_global_ignore_files: Option<bool>,

	/// Honour parent-directory ignore files (`useParentIgnoreFiles`; VS Code
	/// default `false`).
	#[serde(default)]
	pub(crate) use_parent_ignore_files: Option<bool>,

	/// Skip files larger than this many bytes; absent means no limit.
	#[serde(default)]
	pub(crate) max_file_size: Option<u64>,

	/// Stop the walk after this many milliseconds; absent means no limit.
	#[serde(default)]
	pub(crate) timeout_ms: Option<u64>,

	/// Context lines shown before a match (`beforeContext`).
	#[serde(default)]
	pub(crate) before_context: Option<usize>,

	/// Context lines shown after a match (`afterContext`).
	#[serde(default)]
	pub(crate) after_context: Option<usize>,

	/// Land-internal: search id injected by the `search:findInFiles`
	/// wire handler so this provider can poll the matching cooperative
	/// cancellation scope in `Feature::SearchCancellationFlags` (default) or
	/// through the `Feature::Search` reactor handle (`ReactorSearch`).
	#[serde(default, rename = "__searchId")]
	pub(crate) search_id: Option<u64>,

	/// Land-internal: caller-chosen correlation id echoed on the
	/// `sky://search/progress` events this search emits.
	#[serde(default, rename = "clientID")]
	pub(crate) client_id: Option<String>,

	/// Explicit folder roots (`file://` URIs) to search instead of the
	/// main-process workspace folders - the renderer opened a folder via
	/// `?folder=` without syncing it to Mountain.
	#[serde(default)]
	pub(crate) folders: Option<Vec<String>>,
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

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Helpers::DeGlobList::Fn as DeGlobList,
};
use crate::dev_log;
