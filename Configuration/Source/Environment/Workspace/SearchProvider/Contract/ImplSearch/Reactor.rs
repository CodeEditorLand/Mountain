//! # LibraryMountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor: bounded text search under `ReactorSearch`
//!
//! ## Contract
//!
//! - Same wire contract as the default `ImplSearch`: compiles the pattern and
//!   include/exclude globs, walks workspace/explicit folders in parallel with
//!   `ignore::WalkBuilder`, applies hidden/symlink/size/context/timeout
//!   options, and returns `FileMatch` JSON for the requested page.
//! - Collection is bounded: the shared `SearchResults` keeps only the
//!   lexicographically smallest `offset + max_results` distinct `resource`
//!   files (saturating addition; `max_results == 0` retains none). Duplicate
//!   resources append matches in completion order like the default merge. The
//!   final `FinishPage` returns retained files in ascending `resource` order
//!   and applies `skip(offset).take(max_results)`, giving exact parity with the
//!   default full-collect + stable sort + slice.
//! - Progress: with a non-empty `clientId`, a 200 ms task claims only retained
//!   files not yet emitted, clones each claimed file once under the lock, then
//!   serializes and emits `sky://search/progress` (`{ clientId, files }`)
//!   outside the lock. The final flush after the walk only claims files still
//!   retained in the top-K.
//! - Admission: one process-wide `SearchLane` permit is acquired before
//!   `spawn_blocking` and held through the final progress flush, bounding
//!   concurrent walks to `SearchLane::MAX_CONCURRENT_SEARCHES`. A search
//!   cancelled while queued returns the empty page without spawning.
//! - Cancellation flags and per-thread `timeout_ms` deadlines are checked in
//!   the walker exactly as in the default path.
//!
//! ## Limits
//!
//! - Progress is a bounded preview: an earlier tick may emit a file that a
//!   later, smaller `resource` evicts from the top-K, so that file is absent
//!   from the final returned array. Files evicted before being claimed are
//!   never emitted (including by the final flush). The final array is
//!   authoritative.
//! - A timeout that expires while a search is queued does not skip the queue;
//!   the walk starts once admitted and quits at the first walker callback.
//! - Only compiled with `ReactorSearch`.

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

		// Bounded top-K: retain only the files that can land on the
		// requested page after the ascending `resource` sort.
		let AllMatches =
			Arc::new(Mutex::new(SearchResults::ForPage(Offset, MaxResults)));

		let MaxFileSize = Options.max_file_size;

		let TimeoutMs = Options.timeout_ms;

		let BeforeContext = Options.before_context.unwrap_or(0);

		let AfterContext = Options.after_context.unwrap_or(0);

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
		let CancelFlag:Option<Arc<AtomicBool>> =
			Options.search_id.and_then(|ID| {
				self.ApplicationState
					.Feature
					.SearchCancellationFlags
					.read(&ID, |_, F| F.clone())
			});

		// Bounded admission: wait for a lane permit before spawning the
		// blocking walk. A cancellation while queued returns the same empty
		// page a walk would have produced by quitting before any match.
		let SearchPermit =
			SearchLane::Global().Acquire(CancelFlag.clone()).await;

		if SearchPermit.is_none() {
			return Ok(json!([]));
		}

		// Held until the end of this call (walk plus final progress flush).
		let _SearchPermit = SearchPermit;

		let AllMatchesRef = AllMatches.clone();

		let IncludeHidden = Options.include_hidden.unwrap_or(false);

		let FollowSymlinks = Options.follow_symlinks.unwrap_or(true);

		let WalkMatcher = Matcher.clone();

		// Progressive results: when the caller supplied a `clientId`, a
		// task claims newly retained top-K files every 200 ms and emits them
		// on `sky://search/progress`. Serialization and emission happen after
		// the collection lock is released.
		let ProgressDone = Arc::new(AtomicBool::new(false));

		let ProgressTask = match Options.client_id.clone() {
			Some(ClientID) if !ClientID.is_empty() => {
				let Matches = AllMatches.clone();

				let Done = ProgressDone.clone();

				let Handle = self.ApplicationHandle.clone();

				Some(tokio::spawn(async move {
					loop {
						tokio::time::sleep(Duration::from_millis(200)).await;

						let Batch = {
							let mut Guard = match Matches.lock() {
								Ok(Guard) => Guard,

								Err(Poisoned) => Poisoned.into_inner(),
							};

							Guard.TakeProgress()
						};

						EmitProgress(&Handle, &ClientID, Batch);

						if Done.load(Ordering::Relaxed) {
							break;
						}
					}

					let Batch = {
						let mut Guard = match Matches.lock() {
							Ok(Guard) => Guard,

							Err(Poisoned) => Poisoned.into_inner(),
						};

						Guard.TakeProgress()
					};

					EmitProgress(&Handle, &ClientID, Batch);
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
				if CancelFlag
					.as_ref()
					.is_some_and(|F| F.load(Ordering::Relaxed))
				{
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
								Instant::now() + Duration::from_millis(Ms)
							});

							Box::new(move |EntryResult| {
								// Cancelled via search:cancel - stop all walker
								// threads.
								if CancelFlag
									.as_ref()
									.is_some_and(|F| F.load(Ordering::Relaxed))
								{
									return ignore::WalkState::Quit;
								}

								// Timed out - stop the walk the same way.
								if Deadline.is_some_and(|Limit| {
									Instant::now() >= Limit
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

		ProgressDone.store(true, Ordering::Relaxed);

		if let Some(Task) = ProgressTask {
			let _ = Task.await;
		}

		let FinalMatches:Vec<FileMatch> = {
			let mut Guard = M!(Locked(AllMatches));

			let Results = std::mem::take(&mut *Guard);

			drop(Guard);

			Results.FinishPage(Offset, MaxResults)
		};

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

/// Serialize each claimed file once and emit one progress batch outside the
/// collection lock.
fn EmitProgress(Handle:&tauri::AppHandle, ClientID:&str, Batch:Vec<FileMatch>) {
	if Batch.is_empty() {
		return;
	}

	let Files:Vec<Value> = Batch.iter().map(|Each| json!(Each)).collect();

	let _ = Handle.emit(
		"sky://search/progress",
		json!({ "clientId": ClientID, "files": Files }),
	);
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, Instant},
};

use Common::{Error::Common as Error_Common, Search, Search::Trait as _};
use async_trait::async_trait;
use globset::{Glob, GlobMatcher};
use grep_regex::RegexMatcherBuilder;
use grep_searcher::SearcherBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	Environment::{
		MountainEnvironment::MountainEnvironment,
		Workspace::SearchProvider::{
			Helpers::{Folder_Path::Fn as Folder_Path, SearchLane::SearchLane},
			Types::{
				FileMatch::Struct as FileMatch,
				PerFileSink::Struct as PerFileSink,
				SearchResults::Struct as SearchResults,
				TextSearchOptions::Struct as TextSearchOptions,
				TextSearchQuery::Struct as TextSearchQuery,
			},
		},
	},
	dev_log,
};
