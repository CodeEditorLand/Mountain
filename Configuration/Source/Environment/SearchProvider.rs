//! # LibraryMountain::Environment::SearchProvider: `Search::Trait` over `grep-searcher`
//!
//! ## Contract
//!
//! - `TextSearch(<Query>, <Options>) -> Result<Value, Error_Common::Enum>`:
//!   compiles the pattern (plain text escaped unless `isRegExp`;
//!   case/word/multiline flags), walks workspace folders in parallel via
//!   `WalkBuilder` (`.gitignore`/`.ignore` aware), searches each file with a
//!   sink, and returns `FileMatch` objects (`resource`, 1-based `lineNumber`,
//!   `preview` capped at 512 bytes, `columns` as 0-based character ranges).
//! - `MUST` honour cancellation flags from `Feature::SearchCancellationFlags`,
//!   include/exclude globs, hidden files, symlinks, context lines, max file
//!   size, timeout, `max_results`, `offset` and progressive
//!   `sky://search/progress` batches keyed by `clientId` (mechanism: walker
//!   predicate and `PerFileSink`).
//! - Refuses an invalid regex with `InvalidArgument` and propagates query
//!   deserialisation errors (mechanism: `Result`); unreadable files are logged
//!   and skipped; non-UTF-8 bytes are converted lossily.
//! - `MUST` return `Ok(json!([]))` when no workspace folder is open and no
//!   explicit `folders` option is given (the renderer passes `folders` from
//!   `ITextQuery.folderQueries` so a `?folder=` workspace searches without a
//!   main-process workspace sync).
//!
//! ## Limits
//!
//! - Regex capture groups are extracted per line into `captures` (1-based
//!   `index`, 0-based character `start`/`end`); unmatched optional groups are
//!   omitted. The capture list is flat across all matches on the line and is
//!   bounded by the same per-line match cap as `columns`.
//! - Options that fail to deserialise fall back to
//!   `TextSearchOptions::default`; only the query is required.
//! - Invalid include/exclude globs are silently dropped.
//! - Pagination (`offset` / `max_results`) is applied only after all files
//!   matched by the walk have been sorted by `resource`, so pages are
//!   deterministic and agree with one another. The walk is not capped before
//!   sorting: capping in completion order would drop files that belong on the
//!   requested page. Cancellation and `timeout_ms` still bound the walk.
//! - Progressive progress events are emitted only when `clientId` is present
//!   and non-empty.
//! - `TextSearch` returns results to Sky and does not drive the ext-host
//!   `$handleTextSearchResult` callback: Mountain has no streaming
//!   `$startTextSearch` request/response session, so the callback is only
//!   reached through the workbench's own `MainThreadWorkspace` proxy path.
//! - `PruneSearchProviders(<Environment>, <Handle>, <Scheme>)`: removes the
//!   search-provider registrations owned by `Handle` (and any file/text row
//!   registered under a non-empty `Scheme`) from
//!   `MainThread.Services.{FileSearchProviders, TextSearchProviders,
//!   AITextSearchProviders}`; called by the shared bare `$unregisterProvider`
//!   atom so a disposed extension search provider stops being invoked.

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

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Removes the search-provider registrations owned by `Handle` (and any
/// file/text row registered under a non-empty `Scheme`) from the MainThread
/// search-provider registries.
///
/// The bare `$unregisterProvider(handle)` wire name is shared by the file
/// system and search shapes; the shared unregister atom calls this so a
/// disposed extension search provider is no longer invoked by
/// `Workspace::Provider::Trait::{InvokeFileSearchProvider,
/// InvokeTextSearchProvider}`. File/text registrations are keyed by scheme
/// with the handle stored in the entry; AI text-search registrations are
/// keyed by handle.
pub(crate) fn PruneSearchProviders(
	Environment:&MountainEnvironment,

	Handle:u64,

	Scheme:&str,
) {
	let Services = &Environment.ApplicationState.Feature.MainThread.Services;

	let Scheme = Scheme.trim();

	for Registry in
		[&Services.FileSearchProviders, &Services.TextSearchProviders]
	{
		for Key in Registry.Keys() {
			let MatchesHandle = Registry
				.Get(&Key)
				.and_then(|Entry| Entry.get("handle").and_then(Value::as_u64))
				.map(|EntryHandle| EntryHandle == Handle)
				.unwrap_or(false);

			if MatchesHandle || (!Scheme.is_empty() && Key == Scheme) {
				Registry.Remove(&Key);
			}
		}
	}

	Services.AITextSearchProviders.Remove(&Handle.to_string());
}

// Implemented below: regex capture groups, cancellation, include/exclude
// globs, hidden files, symlinks, the max-results cap, context lines, the max
// file size limit, the search timeout, pagination (`offset`) and progressive
// results (`sky://search/progress` batches keyed by the caller's `clientId`).

/// Mirrors VS Code's `ITextSearchQuery` shape (`vs/workbench/services/
/// search/common/search.ts`); sent as slot 0 of the `search:textSearch` call.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
struct TextSearchQuery {
	/// The user's typed query.
	pattern:String,

	/// `isCaseSensitive` (default `false`); sets the regex's case-insensitive
	/// flag to its inverse.
	#[serde(default)]
	is_case_sensitive:Option<bool>,

	/// `isWordMatch` (default `false`); wraps the pattern in word boundaries
	/// via `RegexMatcherBuilder::word(true)`.
	#[serde(default)]
	is_word_match:Option<bool>,

	/// `isRegExp` (default `false`); when `false`, the pattern is
	/// `regex::escape`'d before compilation.
	#[serde(default)]
	is_reg_exp:Option<bool>,

	/// `isMultiline` (default `false`); toggles `.` matching `\n`.
	#[serde(default)]
	is_multiline:Option<bool>,
}

/// Deserialises a JSON field sent as either a single glob string (`"**/*.ts"`)
/// or an array of strings (`["**/*.ts"]`).
///
/// Returns `None` when the field is absent, null, empty, or an empty array;
/// non-string array entries are dropped.
///
/// # Errors
///
/// Returns a deserialisation error when the value is present but is neither
/// a string nor an array.
fn DeGlobList<'de, D>(Deserializer:D) -> Result<Option<Vec<String>>, D::Error>
where
	D: serde::Deserializer<'de>, {
	use serde::de::Error as _;
	use serde_json::Value;

	match Option::<Value>::deserialize(Deserializer)? {
		None | Some(Value::Null) => Ok(None),

		Some(Value::String(S)) if !S.is_empty() => Ok(Some(vec![S])),

		Some(Value::String(_)) => Ok(None),

		Some(Value::Array(Arr)) => {
			let Strs = Arr
				.into_iter()
				.filter_map(|I| I.as_str().map(str::to_owned))
				.filter(|S| !S.is_empty())
				.collect::<Vec<_>>();

			Ok(if Strs.is_empty() { None } else { Some(Strs) })
		},

		Some(Other) => {
			Err(D::Error::custom(format!(
				"expected string or string[]; got {}",
				Other
			)))
		},
	}
}

/// VS Code's `ITextSearchOptions` shape (the second argument to
/// `search:textSearch`). Carries glob patterns for include/exclude
/// filtering and the max results cap.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
struct TextSearchOptions {
	/// Glob patterns to include (e.g. `"**/*.ts"` or `["**/*.ts"]`). If
	/// absent, all files are searched. VS Code sends a single string or an
	/// array; both forms are accepted via `DeGlobList`.
	#[serde(default, deserialize_with = "DeGlobList")]
	include:Option<Vec<String>>,

	/// Glob patterns to exclude (e.g. `"**/node_modules/**"`). Applied on
	/// top of `.gitignore`. Accepts both string and array.
	#[serde(default, deserialize_with = "DeGlobList")]
	exclude:Option<Vec<String>>,

	/// Maximum number of file matches to return (VS Code default: 10 000).
	#[serde(default)]
	max_results:Option<usize>,

	/// Files to skip before returning `max_results` (pagination; the walk
	/// stops at `offset + max_results` files).
	#[serde(default)]
	offset:Option<usize>,

	/// Search hidden files/directories (`.`-prefixed). Default `false`.
	#[serde(default)]
	include_hidden:Option<bool>,

	/// Follow symlinks. Default `true`.
	#[serde(default)]
	follow_symlinks:Option<bool>,

	/// Skip files larger than this many bytes; absent means no limit.
	#[serde(default)]
	max_file_size:Option<u64>,

	/// Stop the walk after this many milliseconds; absent means no limit.
	#[serde(default)]
	timeout_ms:Option<u64>,

	/// Context lines shown before a match (`beforeContext`).
	#[serde(default)]
	before_context:Option<usize>,

	/// Context lines shown after a match (`afterContext`).
	#[serde(default)]
	after_context:Option<usize>,

	/// Land-internal: search id injected by the `search:findInFiles`
	/// wire handler so this provider can poll the matching cooperative
	/// cancellation flag in `Feature::SearchCancellationFlags`.
	#[serde(default, rename = "__searchId")]
	search_id:Option<u64>,

	/// Land-internal: caller-chosen correlation id echoed on the
	/// `sky://search/progress` events this search emits.
	#[serde(default, rename = "clientId")]
	client_id:Option<String>,

	/// Explicit folder roots (`file://` URIs) to search instead of the
	/// main-process workspace folders - the renderer opened a folder via
	/// `?folder=` without syncing it to Mountain.
	#[serde(default)]
	folders:Option<Vec<String>>,
}

/// Resolve one `folders` entry (`file://` URI or absolute path) to a path.
fn Folder_Path(Text:&str) -> Option<PathBuf> {
	match url::Url::parse(Text) {
		Ok(Url) => Url.to_file_path().ok(),

		Err(_) => {
			let Path = PathBuf::from(Text);

			match Path.is_absolute() {
				true => Some(Path),

				false => None,
			}
		},
	}
}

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
struct ColumnRange {
	/// 0-based UTF-8 character offset where the match starts.
	start:u64,

	/// 0-based UTF-8 character offset where the match ends.
	end:u64,
}

/// One matched regex capture group within the preview line.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct CaptureGroup {
	/// 1-based capture group index (group 0 is the whole match and stays in
	/// `columns`).
	index:usize,

	/// 0-based UTF-8 character offset where the group starts.
	start:u64,

	/// 0-based UTF-8 character offset where the group ends.
	end:u64,
}

/// One matching line with its preview, line number, column ranges and
/// optional context lines.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct TextMatch {
	/// Matching line text, trimmed of its newline and capped at 512 bytes.
	preview:String,

	/// 1-based line number (grep-searcher emits 1-based when
	/// `line_number(true)` is configured on the SearcherBuilder).
	line_number:u64,

	/// Per-line ranges where the matcher actually matched. A single
	/// line can contain multiple matches (e.g. `test test test`); each
	/// gets its own range. Empty when match-position lookup failed -
	/// in that case the renderer falls back to highlighting the whole
	/// line.
	columns:Vec<ColumnRange>,

	/// Capture groups of the regex matches on this line, in match order; empty
	/// when the pattern has no capturing groups or they did not participate.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	captures:Vec<CaptureGroup>,

	/// Context lines before the match, in file order; empty unless the
	/// query asked for `beforeContext`.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	context_before:Vec<String>,

	/// Context lines after the match, in file order; empty unless the
	/// query asked for `afterContext`.
	#[serde(skip_serializing_if = "Vec::is_empty")]
	context_after:Vec<String>,
}

/// All matches for one file, keyed by its `file://` URI.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct FileMatch {
	/// URI of the matched file.
	resource:String,

	/// Matches found in the file.
	matches:Vec<TextMatch>,
}

/// Shared result set the per-file sinks merge into.
///
/// `Files` keeps merge-completion order so the progressive
/// `sky://search/progress` batches only ever append; `Index` maps each
/// `resource` URI to its slot in `Files`, turning the per-file merge from a
/// linear scan over every file already found into one tree lookup. Slots
/// never move because `Files` only grows during a search.
#[derive(Default)]
struct SearchResults {
	/// Matched files in merge-completion order.
	Files:Vec<FileMatch>,

	/// `resource` URI to slot in `Files`.
	Index:BBTreeMap<String, usize>,
}

/// Per-file `Sink` that accumulates matches in `own` and merges them into the
/// shared results once in `finish`.
struct PerFileSink {
	/// Path of the file being searched.
	path:PathBuf,

	/// Shared results all per-file sinks merge into.
	results:Arc<Mutex<SearchResults>>,

	/// Cloned per-thread so the sink can re-run the matcher against the
	/// raw line bytes to recover column ranges. `SinkMatch::bytes()`
	/// gives us the matched line but not where in the line the matcher
	/// hit; calling `Matcher::find_at(...)` ourselves is the documented
	/// pattern for recovering that information.
	matcher:RegexMatcher,

	/// Lines seen before the next match, capped at `before_cap`.
	before:Vec<String>,

	/// How many leading context lines one match may carry.
	before_cap:usize,

	/// How many trailing context lines one match may carry.
	after_cap:usize,

	/// How many trailing context lines still belong to the last match.
	after_remaining:usize,

	/// Matches accumulated for this file only. Merged into the shared
	/// results once in `finish`, so a search does not lock the results
	/// mutex and linearly scan them per match.
	own:Vec<TextMatch>,
}

impl Sink for PerFileSink {
	type Error = io::Error;

	/// Records one matching line with its preview, line number and column
	/// ranges, and resets the trailing-context budget.
	fn matched(
		&mut self,

		_Searcher:&Searcher,

		Mat:&SinkMatch<'_>,
	) -> Result<bool, Self::Error> {
		let RawLine = Mat.bytes();

		// Trim trailing newline so the preview text the renderer shows
		// doesn't carry a stray empty line break.
		let TrimmedLen = if RawLine.ends_with(b"\r\n") {
			RawLine.len().saturating_sub(2)
		} else if RawLine.last() == Some(&b'\n') {
			RawLine.len().saturating_sub(1)
		} else {
			RawLine.len()
		};

		let LineBytes = &RawLine[..TrimmedLen];

		// Cap preview length at 512 bytes - super-long minified lines
		// would otherwise force the renderer to layout massive rows
		// AND make the byte→char map below grow proportionally.
		const PreviewByteCap:usize = 512;

		let CapBytes = LineBytes.len().min(PreviewByteCap);

		// Round down to the nearest UTF-8 boundary so `from_utf8_lossy`
		// doesn't replace half a multibyte char with U+FFFD.
		let SafeCap = (0..=CapBytes)
			.rev()
			.find(|&I| {
				I == 0 || I == LineBytes.len() || (LineBytes[I] & 0xC0) != 0x80
			})
			.unwrap_or(0);

		let Preview =
			String::from_utf8_lossy(&LineBytes[..SafeCap]).to_string();

		// `line_number(true)` was set on the SearcherBuilder so this
		// returns Some(n) (1-based). Default to 1 if we somehow lose
		// it - rendering "line 0" looked wrong even when the rest of
		// the data was correct.
		let LineNumber = Mat.line_number().unwrap_or(1);

		// Build a byte→char map ONCE per line so every column lookup
		// is O(log n) (binary search) instead of O(n) (the previous
		// `char_indices().position()` per call). On lines with many
		// matches this collapses the per-line work from quadratic to
		// linear, which is the difference between a 6 s search and a
		// minutes-long hang on workspaces that contain match-dense
		// minified bundles.
		let mut CharBoundaries:Vec<usize> =
			Vec::with_capacity(Preview.len() / 2 + 1);

		for (B, _) in Preview.char_indices() {
			CharBoundaries.push(B);
		}

		CharBoundaries.push(Preview.len()); // Sentinel for end-of-string.

		let ByteToChar = |Byte:usize| -> u64 {
			match CharBoundaries.binary_search(&Byte) {
				Ok(Index) => Index as u64,

				Err(Index) => Index as u64,
			}
		};

		// Walk the line bytes and collect every sub-line range the
		// matcher hits. Multiple matches per line are common
		// (e.g. searching for `test` in `test test`); each becomes its
		// own ColumnRange so the renderer underlines them all. Cap at
		// `MaxColumnsPerLine` to bound work on pathological lines
		// where a regex matches every character (e.g. `.` or `\w`
		// against a long minified line).
		const MaxColumnsPerLine:usize = 100;

		let mut Columns:Vec<ColumnRange> = Vec::new();

		let mut CaptureGroups:Vec<CaptureGroup> = Vec::new();

		let CaptureCount = self.matcher.capture_count();

		let mut Caps = self.matcher.new_captures().ok();

		let mut StartByte = 0usize;

		// Search within the truncated preview so columns line up with
		// the preview text the renderer will display.
		let SearchBytes = &LineBytes[..SafeCap];

		while StartByte <= SearchBytes.len()
			&& Columns.len() < MaxColumnsPerLine
		{
			// Prefer the captures API when the pattern has groups: it yields
			// the whole match (group 0) plus every participating capture.
			let (WholeStart, WholeEnd) = match Caps.as_mut() {
				Some(Caps) if CaptureCount > 1 => {
					match self.matcher.captures_at(
						SearchBytes,
						StartByte,
						&mut *Caps,
					) {
						Ok(true) => {
							let Some(Whole) = Caps.get(0) else {
								break;
							};

							for Index in 1..Caps.len() {
								if let Some(Group) = Caps.get(Index) {
									CaptureGroups.push(CaptureGroup {
										end:ByteToChar(Group.end()),
										index:Index,
										start:ByteToChar(Group.start()),
									});
								}
							}

							(Whole.start(), Whole.end())
						},

						_ => break,
					}
				},

				_ => {
					match self.matcher.find_at(SearchBytes, StartByte) {
						Ok(Some(M)) => (M.start(), M.end()),

						_ => break,
					}
				},
			};

			if WholeStart >= SearchBytes.len() {
				break;
			}

			Columns.push(ColumnRange {
				end:ByteToChar(WholeEnd),
				start:ByteToChar(WholeStart),
			});

			// `WholeEnd == WholeStart` happens for zero-width matches
			// (e.g. `\b`); advance by one byte to avoid an infinite loop.
			StartByte =
				if WholeEnd == WholeStart { WholeEnd + 1 } else { WholeEnd };
		}

		let NewMatch = TextMatch {
			captures:CaptureGroups,

			columns:Columns,

			context_after:Vec::new(),

			context_before:std::mem::take(&mut self.before),

			line_number:LineNumber,

			preview:Preview,
		};

		self.after_remaining = self.after_cap;

		// Accumulate per file; `finish` merges once into the shared results.
		self.own.push(NewMatch);

		// Continue searching
		Ok(true)
	}

	/// Context lines around a match: `After` lines attach to the last match
	/// of this file, `Before` lines accumulate for the next match.
	fn context(
		&mut self,

		_Searcher:&Searcher,

		Context:&SinkContext<'_>,
	) -> Result<bool, Self::Error> {
		let RawLine = Context.bytes();

		let TrimmedLen = if RawLine.ends_with(b"\r\n") {
			RawLine.len().saturating_sub(2)
		} else if RawLine.last() == Some(&b'\n') {
			RawLine.len().saturating_sub(1)
		} else {
			RawLine.len()
		};

		let Line = String::from_utf8_lossy(&RawLine[..TrimmedLen]).to_string();

		match Context.kind() {
			grep_searcher::SinkContextKind::Before => {
				if self.before_cap > 0 {
					self.before.push(Line);

					if self.before.len() > self.before_cap {
						self.before.remove(0);
					}
				}
			},

			grep_searcher::SinkContextKind::After => {
				if self.after_remaining > 0 {
					self.after_remaining -= 1;

					if let Some(Last) = self.own.last_mut() {
						Last.context_after.push(Line);
					}
				}
			},

			grep_searcher::SinkContextKind::Other => {},
		}

		Ok(true)
	}

	/// Merge this file's matches into the shared results once per file.
	fn finish(
		&mut self,

		_Searcher:&Searcher,

		_:&SinkFinish,
	) -> Result<(), Self::Error> {
		if self.own.is_empty() {
			return Ok(());
		}

		let FileURI = url::Url::from_file_path(&self.path)
			.map_err(|_| {
				io::Error::new(
					io::ErrorKind::InvalidInput,
					"Could not convert path to URL",
				)
			})?
			.to_string();

		let mut ResultsGuard = self.results.lock().map_err(|Error| {
			io::Error::new(io::ErrorKind::Other, Error.to_string())
		})?;

		let Own = std::mem::take(&mut self.own);

		match ResultsGuard.Index.get(&FileURI).copied() {
			Some(Index) => {
				ResultsGuard.Files[Index].matches.extend(Own);
			},

			None => {
				let Index = ResultsGuard.Files.len();

				let _ = ResultsGuard.Index.insert(FileURI.clone(), Index);

				ResultsGuard
					.Files
					.push(FileMatch { matches:Own, resource:FileURI });
			},
		}

		Ok(())
	}
}

#[async_trait]
impl Search::Trait for MountainEnvironment {
	/// Runs a text search over the open workspace folders and returns the
	/// matching files as a JSON array of `FileMatch` objects.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the pattern fails to compile, and
	/// propagates query deserialisation errors.
	async fn TextSearch(
		&self,

		QueryValue:Value,

		OptionsValue:Value,
	) -> Result<Value, Error_Common::Enum> {
		let Query:TextSearchQuery = serde_json::from_value(QueryValue)?;

		let Options:TextSearchOptions =
			M!(serde_json::from_value(OptionsValue) |> Default);

		dev_log!(
			"search",
			"[SearchProvider] Performing text search for: {:?}",
			Query
		);

		let mut Builder = RegexMatcherBuilder::new();

		Builder
			.case_insensitive(!Query.is_case_sensitive.unwrap_or(false))
			.word(Query.is_word_match.unwrap_or(false))
			.multi_line(Query.is_multiline.unwrap_or(false));

		// When `isRegExp` is false/missing (the default for the Search
		// view's plain-text mode), escape the pattern so literal
		// searches for strings containing regex metacharacters
		// (`.`, `(`, `[`, `*`, `?`, etc.) don't crash the compiler
		// or silently match the wrong thing.
		let CompiledPattern = if Query.is_reg_exp.unwrap_or(false) {
			Query.pattern.clone()
		} else {
			regex::escape(&Query.pattern)
		};

		let Matcher = Builder.build(&CompiledPattern).map_err(|Error| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"pattern".into(),
				Reason:Error.to_string(),
			}
		})?;

		// Pre-compile include/exclude glob patterns so the walker can
		// filter files cheaply without regex overhead per-entry.
		let IncludePatterns:Vec<GlobMatcher> = M!(Options.include |> Default)
			.iter()
			.filter_map(|P| Glob::new(P).ok().map(|G| G.compile_matcher()))
			.collect();

		let ExcludePatterns:Vec<GlobMatcher> = M!(Options.exclude |> Default)
			.iter()
			.filter_map(|P| Glob::new(P).ok().map(|G| G.compile_matcher()))
			.collect();

		let MaxResults = Options.max_results.unwrap_or(10_000);

		let Offset = Options.offset.unwrap_or(0);

		// Pagination is applied after the deterministic resource sort below.
		// Do not cap the walk at `max_results + offset` in completion order:
		// the parallel walk appends files in completion order, so an early
		// cap would drop files that sort onto the requested page.

		let MaxFileSize = Options.max_file_size;

		let TimeoutMs = Options.timeout_ms;

		let BeforeContext = Options.before_context.unwrap_or(0);

		let AfterContext = Options.after_context.unwrap_or(0);

		let AllMatches = Arc::new(Mutex::new(SearchResults::default()));

		let Folders:Vec<PathBuf> = match Options.folders.as_deref() {
			Some(Explicit) if !Explicit.is_empty() => {
				Explicit.iter().filter_map(|Each| Folder_Path(Each)).collect()
			},

			_ => {
				self.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.clone()
					.into_iter()
					.filter_map(|Folder| Folder.URI.to_file_path().ok())
					.collect()
			},
		};

		if Folders.is_empty() {
			dev_log!(
				"search",
				"warn: [SearchProvider] No workspace folders to search in."
			);

			return Ok(json!([]));
		}

		// Cooperative cancellation: the wire handler registered a flag
		// under `__searchID` before calling us. The walker polls it per
		// entry - this is the only mechanism that can stop the
		// synchronous parallel walk mid-flight (task aborts only land at
		// await points).
		let CancelFlag:Option<Arc<std::sync::atomic::AtomicBool>> =
			Options.search_id.and_then(|ID| {
				self.ApplicationState
					.Feature
					.SearchCancellationFlags
					.read(&ID, |_, F| F.clone())
			});

		let AllMatchesRef = AllMatches.clone();

		let IncludeHidden = Options.include_hidden.unwrap_or(false);

		let FollowSymlinks = Options.follow_symlinks.unwrap_or(true);

		let WalkMatcher = Matcher.clone();

		// Progressive results: when the caller supplied a `clientId`, a
		// task snapshots the matches every 200 ms and emits only the
		// files that appeared since the previous tick on
		// `sky://search/progress`, so the search view fills in while the
		// walk is still running.
		let ProgressDone = Arc::new(std::sync::atomic::AtomicBool::new(false));

		let ProgressTask = match Options.client_id.clone() {
			Some(ClientID) if !ClientID.is_empty() => {
				let Matches = AllMatches.clone();

				let Done = ProgressDone.clone();

				let Handle = self.ApplicationHandle.clone();

				Some(tokio::spawn(async move {
					let mut Emitted = 0usize;

					loop {
						tokio::time::sleep(std::time::Duration::from_millis(
							200,
						))
						.await;

						let Batch:Vec<Value> = {
							let Guard = match Matches.lock() {
								Ok(Guard) => Guard,

								Err(Poisoned) => Poisoned.into_inner(),
							};

							let New:Vec<Value> = Guard
								.Files
								.iter()
								.skip(Emitted)
								.map(|Each| json!(Each))
								.collect();

							Emitted = Guard.Files.len();

							New
						};

						if !Batch.is_empty() {
							let _ = Handle.emit(
								"sky://search/progress",
								json!({ "clientId": ClientID, "files": Batch }),
							);
						}

						if Done.load(std::sync::atomic::Ordering::Relaxed) {
							break;
						}
					}

					let Batch:Vec<Value> = {
						(match Matches.lock() {
							Ok(Guard) => Guard,

							Err(Poisoned) => Poisoned.into_inner(),
						})
						.Files
						.iter()
						.skip(Emitted)
						.map(|Each| json!(Each))
						.collect()
					};

					if !Batch.is_empty() {
						let _ = Handle.emit(
							"sky://search/progress",
							json!({ "clientId": ClientID, "files": Batch }),
						);
					}
				}))
			},

			_ => None,
		};

		// The parallel walk is pure blocking CPU/IO work; running it on
		// the async executor would pin a tokio worker thread for the
		// whole search AND make the task abort in `search:cancel`
		// meaningless. `spawn_blocking` moves it to the blocking pool.

		match tokio::task::spawn_blocking(move || {
			for FolderPath in Folders {
				if CancelFlag.as_ref().is_some_and(|F| {
					F.load(std::sync::atomic::Ordering::Relaxed)
				}) {
					break;
				}

				{
					{
						let mut WalkBuilderInst = WalkBuilder::new(&FolderPath);

						// Hidden files: off by default unless caller opts in.
						WalkBuilderInst.hidden(!IncludeHidden);

						// Symlinks: follow by default.
						WalkBuilderInst.follow_links(FollowSymlinks);

						let Matcher = WalkMatcher.clone();

						let AllMatchesWalker = AllMatchesRef.clone();

						let IncludePatterns = IncludePatterns.clone();

						let ExcludePatterns = ExcludePatterns.clone();

						let FolderPathClone = FolderPath.clone();

						let CancelFlag = CancelFlag.clone();

						WalkBuilderInst.build_parallel().run(move || {
							let mut Searcher = SearcherBuilder::new()
								.line_number(true)
								.before_context(BeforeContext)
								.after_context(AfterContext)
								.build();

							let Matcher = Matcher.clone();

							let AllMatches = AllMatchesWalker.clone();

							let IncludePatterns = IncludePatterns.clone();

							let ExcludePatterns = ExcludePatterns.clone();

							let FolderPath = FolderPathClone.clone();

							let CancelFlag = CancelFlag.clone();

							let Deadline = TimeoutMs.map(|Ms| {
								std::time::Instant::now()
									+ std::time::Duration::from_millis(Ms)
							});

							Box::new(move |EntryResult| {
								// Cancelled via search:cancel - stop all walker
								// threads.
								if CancelFlag.as_ref().is_some_and(|F| {
									F.load(std::sync::atomic::Ordering::Relaxed)
								}) {
									return ignore::WalkState::Quit;
								}

								// Timed out - stop the walk the same way.
								if Deadline.is_some_and(|Limit| {
									std::time::Instant::now() >= Limit
								}) {
									return ignore::WalkState::Quit;
								}

								match EntryResult {
									Ok(Entry) => {
										if Entry
											.file_type()
											.map_or(false, |ft| ft.is_file())
										{
											let EntryPath = Entry.path();

											// Apply include/exclude glob
											// patterns relative
											// to the workspace folder so
											// `**/*.ts` matches
											// nested files without requiring
											// absolute paths.
											let RelPath = EntryPath
												.strip_prefix(&FolderPath)
												.unwrap_or(EntryPath)
												.to_string_lossy();

											// Exclude takes priority over
											// include.

											if !ExcludePatterns.is_empty()
												&& ExcludePatterns.iter().any(
													|P| P.is_match(&*RelPath),
												) {
												return ignore::WalkState::Continue;
											}

											if !(IncludePatterns.is_empty()
												|| IncludePatterns.iter().any(
													|P| P.is_match(&*RelPath),
												)) {
												return ignore::WalkState::Continue;
											}

											// Skip files over the configured
											// size cap.
											if let Some(Cap) = MaxFileSize {
												if let Ok(Meta) =
													Entry.metadata()
												{
													if Meta.len() > Cap {
														return ignore::WalkState::Continue;
													}
												}
											}

											let Sink = PerFileSink {
												after_cap:AfterContext,
												after_remaining:0,
												before:Vec::new(),
												before_cap:BeforeContext,
												matcher:Matcher.clone(),
												own:Vec::new(),
												path:EntryPath.to_path_buf(),
												results:AllMatches.clone(),
											};

											match Searcher.search_path(
												&Matcher, EntryPath, Sink,
											) {
												Err(Error) => {
													dev_log!(
														"search",
														"warn: [SearchProvider] Error \
														 searching path {}: {}",
														EntryPath.display(),
														Error
													);
												},

												Ok(_) => {},
											}
										}
									},

									Err(_) => {},
								}

								ignore::WalkState::Continue
							})
						});
					}
				}
			}
		})
		.await
		{
			Err(Error) => {
				dev_log!(
					"search",
					"warn: [SearchProvider] search walk task failed: {}",
					Error
				);
			},

			Ok(_) => {},
		}

		ProgressDone.store(true, std::sync::atomic::Ordering::Relaxed);

		if let Some(Task) = ProgressTask {
			let _ = Task.await;
		}

		let mut FinalMatches = M!(Locked(AllMatches)).Files.clone();

		// Deterministic order so paginated calls agree on which files are
		// on which page: the parallel walk appends in completion order.
		FinalMatches.sort_by(|Left, Right| Left.resource.cmp(&Right.resource));

		let FinalMatches:Vec<FileMatch> =
			FinalMatches.into_iter().skip(Offset).take(MaxResults).collect();

		let TotalLineMatches:usize =
			FinalMatches.iter().map(|F| F.matches.len()).sum();

		dev_log!(
			"search",
			"[SearchProvider] returned {} files / {} line-matches for \
			 pattern={:?}",
			FinalMatches.len(),
			TotalLineMatches,
			Query.pattern
		);

		Ok(json!(FinalMatches))
	}
}
