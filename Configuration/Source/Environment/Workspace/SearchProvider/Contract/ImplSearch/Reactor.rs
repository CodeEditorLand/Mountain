//! # LibraryMountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor: bounded text search under `ReactorSearch`
//!
//! ## Contract
//!
//! - Same wire contract as the default `ImplSearch`: compiles the pattern and
//!   include/exclude globs, walks workspace/explicit folders in parallel with
//!   `ignore::WalkBuilder`, applies hidden/symlink/size/context/timeout
//!   options, and returns the engine-emitted page `{ files: FileMatch[],
//!   limitHit, messages }` for the requested page. Empty/whitespace-only
//!   patterns and invalid include/exclude globs are refused with
//!   `InvalidArgument`; a cancelled or empty-root search returns the cancelled
//!   empty page.
//! - Collection is bounded: the shared `SearchResults` keeps only the
//!   lexicographically smallest `offset + max_results` distinct `resource`
//!   files (saturating addition; `max_results == 0` retains none). Duplicate
//!   resources append matches in completion order like the default merge. The
//!   final `FinishPage` returns retained files in ascending `resource` order
//!   and applies `skip(offset).take(max_results)`, giving exact parity with the
//!   default full-collect + stable sort + slice.
//! - Progress: with a non-empty `clientID`, a 200 ms task claims only retained
//!   files not yet emitted, clones each claimed file once under the lock, then
//!   serializes and emits `sky://search/progress` (`{ clientID, files }`)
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
//! - Under `ReactorBestEffort`, a walk that stops at its `timeout_ms` deadline
//!   still returns the same JSON array shape, but sets `timed_out`/`partial`
//!   counters and records a bounded `Timeout` gap (with the retained file count
//!   and elapsed time); a cancelled walk records a `Cancelled` gap, a failed
//!   walk task a `WalkFailed` gap, a per-file search error a `FileError` gap,
//!   and a failed `sky://search/progress` emit a `ProgressEmitFailed` gap.
//!   `Degradation::Diagnostics::Snapshot()` exposes them. With
//!   `ReactorBestEffort` off this accounting is not compiled and the path is
//!   unchanged.
//! - Only compiled with `ReactorSearch`.

#[async_trait]
impl Search::WorkbenchSearch for MountainEnvironment {
	/// Runs a text search over the open workspace folders and returns the
	/// matching files as a JSON array of `FileMatch` objects.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the pattern fails to compile, and
	/// propagates query deserialisation errors.
	async fn TextSearch(
		&self,

		QueryValue: Value,

		OptionsValue: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let Query: TextSearchQuery = serde_json::from_value(QueryValue)?;

		let Options: TextSearchOptions =
			M!(serde_json::from_value(OptionsValue) |> Default);

		// Host-side root/pattern normalization: an empty or whitespace-only
		// pattern and invalid include/exclude globs are typed refusals instead
		// of a silent empty page or a silently ignored filter.
		if Query.pattern.trim().is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "pattern".into(),
				Reason: "text search pattern must not be empty".into(),
			});
		}

		for Pattern in M!(Options.include.clone() |> Default).iter() {
			Glob::new(Pattern).map_err(|Error| {
				Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "include".into(),
					Reason: Error.to_string(),
				}
			})?;
		}

		for Pattern in M!(Options.exclude.clone() |> Default).iter() {
			Glob::new(Pattern).map_err(|Error| {
				Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "exclude".into(),
					Reason: Error.to_string(),
				}
			})?;
		}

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
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "pattern".into(),
				Reason: Error.to_string(),
			}
		})?;

		// Pre-compile include/exclude glob patterns so the walker can
		// filter files cheaply without regex overhead per-entry.
		let IncludePatterns: Vec<GlobMatcher> = M!(Options.include |> Default)
			.iter()
			.filter_map(|P| Glob::new(P).ok().map(|G| G.compile_matcher()))
			.collect();

		let ExcludePatterns: Vec<GlobMatcher> = M!(Options.exclude |> Default)
			.iter()
			.filter_map(|P| Glob::new(P).ok().map(|G| G.compile_matcher()))
			.collect();

		let MaxResults = Options.max_results.unwrap_or(10_000);

		let Offset = Options.offset.unwrap_or(0);

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		#[cfg(feature = "ReactorBestEffort")]
		let SearchStarted = Clock.Uptime();

		#[cfg(not(feature = "ReactorBestEffort"))]
		let SearchStarted = Clock.Uptime();

		// Bounded top-K: retain only the files that can land on the
		// requested page after the ascending `resource` sort.
		let AllMatches =
			Arc::new(Mutex::new(SearchResults::ForPage(Offset, MaxResults)));

		let MaxFileSize = Options.max_file_size;

		let TimeoutMs = Options.timeout_ms;

		let BeforeContext = Options.before_context.unwrap_or(0);

		let AfterContext = Options.after_context.unwrap_or(0);

		let Folders: Vec<PathBuf> = match Options.folders.as_deref() {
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

			return Ok(json!(SearchOutcome::Cancelled()));
		}

		// Cooperative cancellation: the wire handler registered a scope
		// handle under `__searchID` before calling us. The walker polls it
		// per entry - this is the only mechanism that can stop the
		// synchronous parallel walk mid-flight (task aborts only land at
		// await points).
		let CancelFlag: Option<Cancellation> =
			Options.search_id.and_then(|ID| {
				self.ApplicationState.Feature.Search.CancellationFlag(ID)
			});

		#[cfg(feature = "ReactorBestEffort")]
		let CancelFlagOutcome = CancelFlag.clone();

		// Always available so the engine reports a cancelled walk in
		// `limitHit`/`messages` whether or not the bounded degradation
		// accounting is compiled in.
		let CancellationProbe = CancelFlag.clone();

		// Bounded admission: wait for a lane permit before spawning the
		// blocking walk. A cancellation while queued returns the same empty
		// page a walk would have produced by quitting before any match.
		let SearchPermit =
			SearchLane::Global().Acquire(CancelFlag.clone()).await;

		if SearchPermit.is_none() {
			#[cfg(feature = "ReactorBestEffort")]
			Degradation::Diagnostics::Shared()
				.RecordCancelled(&Query.pattern, 0);

			return Ok(json!(SearchOutcome::Cancelled()));
		}

		// Held until the end of this call (walk plus final progress flush).
		let _SearchPermit = SearchPermit;

		let AllMatchesRef = AllMatches.clone();

		let IncludeHidden = Options.include_hidden.unwrap_or(false);

		let FollowSymlinks = Options.follow_symlinks.unwrap_or(true);

		// Ignore-file semantics matching VS Code's folder-query flags
		// (`useIgnoreFiles`, `useGlobalIgnoreFiles`, `useParentIgnoreFiles`).
		let UseIgnoreFiles = Options.use_ignore_files.unwrap_or(true);

		let UseGlobalIgnoreFiles =
			Options.use_global_ignore_files.unwrap_or(false);

		let UseParentIgnoreFiles =
			Options.use_parent_ignore_files.unwrap_or(false);

		let WalkMatcher = Matcher.clone();

		// Progressive results: when the caller supplied a `clientID`, a
		// task claims newly retained top-K files every 200 ms and emits them
		// on `sky://search/progress`. Serialization and emission happen after
		// the collection lock is released.
		let ProgressDone = Arc::new(AtomicBool::new(false));

		let ProgressTask = match Options.client_id.clone() {
			Some(ClientID) if !ClientID.is_empty() => {
				let Matches = AllMatches.clone();

				let Done = ProgressDone.clone();

				let Handle = self.ApplicationHandle.clone();

				Some(
					Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							loop {
								tokio::time::sleep(Duration::from_millis(200))
									.await;

								EmitProgress(&Handle, &ClientID, {
									let mut Guard = match Matches.lock() {
										Ok(Guard) => Guard,

										Err(Poisoned) => Poisoned.into_inner(),
									};

									Guard.TakeProgress()
								});

								if Done.load(Ordering::Relaxed) {
									break;
								}
							}

							EmitProgress(&Handle, &ClientID, {
								let mut Guard = match Matches.lock() {
									Ok(Guard) => Guard,

									Err(Poisoned) => Poisoned.into_inner(),
								};

								Guard.TakeProgress()
							});
						},
					)
					.expect("Hosted::Execution spawn requires a Tokio runtime"),
				)
			},

			_ => None,
		};

		// The parallel walk is pure blocking CPU/IO work; running it on
		// the async executor would pin a tokio worker thread for the
		// whole search AND make the task abort in `search:cancel`
		// meaningless. `spawn_blocking` moves it to the blocking pool.

		#[cfg(feature = "ReactorBestEffort")]
		let TimedOut = Arc::new(AtomicBool::new(false));

		#[cfg(feature = "ReactorBestEffort")]
		let TimedOutWalker = TimedOut.clone();

		#[cfg(feature = "ReactorBestEffort")]
		let PatternForWalker = Query.pattern.clone();

		match Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || {
				for FolderPath in Folders {
					if CancelFlag.as_ref().is_some_and(|F| F.Is_Cancelled()) {
						break;
					}

					{
						{
							let mut WalkBuilderInst =
								WalkBuilder::new(&FolderPath);

							// Hidden files: off by default unless caller opts
							// in.
							WalkBuilderInst.hidden(!IncludeHidden);

							// Symlinks: follow by default.
							WalkBuilderInst.follow_links(FollowSymlinks);

							// `.gitignore`/`.ignore` follow `useIgnoreFiles`;
							// global gitignore and parent ignore files default
							// off like VS Code.
							WalkBuilderInst.git_ignore(UseIgnoreFiles);

							WalkBuilderInst.git_exclude(UseIgnoreFiles);

							WalkBuilderInst.ignore(UseIgnoreFiles);

							WalkBuilderInst.git_global(
								UseIgnoreFiles && UseGlobalIgnoreFiles,
							);

							WalkBuilderInst.parents(UseParentIgnoreFiles);

							let Matcher = WalkMatcher.clone();

							let AllMatchesWalker = AllMatchesRef.clone();

							let IncludePatterns = IncludePatterns.clone();

							let ExcludePatterns = ExcludePatterns.clone();

							let FolderPathClone = FolderPath.clone();

							let CancelFlag = CancelFlag.clone();

							#[cfg(feature = "ReactorBestEffort")]
							let TimedOutThread = TimedOutWalker.clone();

							#[cfg(feature = "ReactorBestEffort")]
							let PatternForThread = PatternForWalker.clone();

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

								#[cfg(feature = "ReactorBestEffort")]
								let TimedOut = TimedOutThread.clone();

								#[cfg(feature = "ReactorBestEffort")]
								let PatternForCallback =
									PatternForThread.clone();

								let Deadline = TimeoutMs.map(|Ms| {
									Clock.Uptime().saturating_add(
										Duration::from_millis(Ms),
									)
								});

								Box::new(move |EntryResult| {
									// Cancelled via search:cancel - stop all
									// walker threads.
									if CancelFlag
										.as_ref()
										.is_some_and(|F| F.Is_Cancelled())
									{
										return ignore::WalkState::Quit;
									}

									// Timed out - stop the walk the same way.
									#[cfg(feature = "ReactorBestEffort")]
									if Degradation::NoteDeadline(
										Deadline,
										Clock.Uptime(),
										&TimedOut,
									) {
										return ignore::WalkState::Quit;
									}

									#[cfg(not(feature = "ReactorBestEffort"))]
									if Deadline.is_some_and(|Limit| {
										Clock.Uptime() >= Limit
									}) {
										return ignore::WalkState::Quit;
									}

									match EntryResult {
										Ok(Entry) => {
											if Entry
												.file_type()
												.map_or(false, |ft| {
													ft.is_file()
												}) {
												let EntryPath = Entry.path();

												// Apply include/exclude glob
												// patterns relative
												// to the workspace folder so
												// `**/*.ts` matches
												// nested files without
												// requiring absolute paths.
												let RelPath = EntryPath
													.strip_prefix(&FolderPath)
													.unwrap_or(EntryPath)
													.to_string_lossy();

												// Exclude takes priority over
												// include.

												if !ExcludePatterns.is_empty()
													&& ExcludePatterns
														.iter()
														.any(|P| {
															P.is_match(
																&*RelPath,
															)
														}) {
													return ignore::WalkState::Continue;
												}

												if !(IncludePatterns.is_empty()
													|| IncludePatterns
														.iter()
														.any(|P| {
															P.is_match(
																&*RelPath,
															)
														})) {
													return ignore::WalkState::Continue;
												}

												// Skip files over the
												// configured size cap.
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
													after_cap: AfterContext,
													after_remaining: 0,
													before: Vec::new(),
													before_cap: BeforeContext,
													matcher: Matcher.clone(),
													own: Vec::new(),
													path: EntryPath
														.to_path_buf(),
													results: AllMatches.clone(),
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

														#[cfg(feature = "ReactorBestEffort")]
													Degradation::Diagnostics::Shared()
														.RecordFileError(
															&PatternForCallback,

															&EntryPath
																.display()
																.to_string(),

															&Error.to_string(),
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
			},
		)
		.await
		.await
		{
			Err(Error) => {
				dev_log!(
					"search",
					"warn: [SearchProvider] search walk task failed: {}",
					Error
				);

				#[cfg(feature = "ReactorBestEffort")]
				Degradation::Diagnostics::Shared()
					.RecordWalkFailed(&Query.pattern, &Error.to_string());
			},

			Ok(_) => {},
		}

		ProgressDone.store(true, Ordering::Relaxed);

		if let Some(Task) = ProgressTask {
			let _ = Task.await;
		}

		let FinalMatches: Vec<FileMatch> = {
			let mut Guard = M!(Locked(AllMatches));

			let Results = std::mem::take(&mut *Guard);

			drop(Guard);

			Results.FinishPage(Offset, MaxResults)
		};

		let TotalLineMatches: usize =
			FinalMatches.iter().map(|F| F.matches.len()).sum();

		// The engine reports its own limit state: the page is full when it has
		// `max_results` files, or when the walk stopped at its deadline (or at
		// a cooperative cancellation) and returned a bounded partial page. The
		// boundary only marshals `{ files, limitHit, messages }`.
		let DeadlineReached = TimeoutMs.is_some_and(|Ms| {
			Clock.Uptime().saturating_sub(SearchStarted)
				>= Duration::from_millis(Ms)
		});

		let CancelledWalk =
			CancellationProbe.as_ref().is_some_and(|F| F.Is_Cancelled());

		let LimitHit = FinalMatches.len() >= MaxResults
			|| DeadlineReached
			|| CancelledWalk;

		let Messages: Vec<String> = if DeadlineReached {
			vec![format!(
				"search stopped at timeout_ms={:?} after returning {} file(s)",
				TimeoutMs,
				FinalMatches.len()
			)]
		} else if CancelledWalk {
			vec!["search cancelled before completing".to_string()]
		} else {
			Vec::new()
		};

		let Outcome =
			SearchOutcome::Of(FinalMatches.clone(), LimitHit, Messages);

		dev_log!(
			"search",
			"[SearchProvider] returned {} files / {} line-matches for \
			 pattern={:?}",
			FinalMatches.len(),
			TotalLineMatches,
			Query.pattern
		);

		#[cfg(feature = "ReactorBestEffort")]
		{
			let ElapsedMillis = u64::try_from(
				Clock.Uptime().saturating_sub(SearchStarted).as_millis(),
			)
			.unwrap_or(u64::MAX);

			if TimedOut.load(Ordering::Relaxed) {
				let Detail = format!(
					"search walk hit timeout_ms={:?} after {} ms; returning \
					 {} retained file(s) as a partial page",
					TimeoutMs,
					ElapsedMillis,
					FinalMatches.len()
				);

				Degradation::Diagnostics::Shared().RecordTimeout(
					&Query.pattern,
					Options.client_id.as_deref(),
					FinalMatches.len(),
					ElapsedMillis,
					&Detail,
				);

				dev_log!("search", "warn: [SearchProvider] {}", Detail);
			} else if CancelFlagOutcome
				.as_ref()
				.is_some_and(|F| F.Is_Cancelled())
			{
				Degradation::Diagnostics::Shared()
					.RecordCancelled(&Query.pattern, FinalMatches.len());
			}
		}

		Ok(json!(Outcome))
	}
}

/// Serialize each claimed file once and emit one progress batch outside the
/// collection lock.
fn EmitProgress(
	Handle: &tauri::AppHandle,

	ClientID: &str,

	Batch: Vec<FileMatch>,
) {
	if Batch.is_empty() {
		return;
	}

	let Files: Vec<Value> = Batch.iter().map(|Each| json!(Each)).collect();

	#[cfg(feature = "ReactorBestEffort")]
	{
		if let Err(Error) = Handle.emit(
			"sky://search/progress",
			json!({ "clientID": ClientID, "files": Files }),
		) {
			Degradation::Diagnostics::Shared().RecordProgressEmitFailed(
				ClientID,
				Batch.len(),
				&Error.to_string(),
			);

			dev_log!(
				"search",
				"warn: [SearchProvider] progress emit failed for client {}: {}",
				ClientID,
				Error
			);
		}
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			Handle,
			"sky://search/progress",
			json!({ "clientID": ClientID, "files": Files }),
		);
	}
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

use Common::{
	Error::Common as Error_Common,
	Search,
	Search::WorkbenchSearch as _,
};
use Hosted::Time::Scope::Scope as Cancellation;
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
				FileMatch::TypesFileMatchRowType as FileMatch,
				PerFileSink::TypesPerFileSink as PerFileSink,
				SearchOutcome::TypesSearchOutcomeRow as SearchOutcome,
				SearchResults::TypesSearchResultsRow as SearchResults,
				TextSearchOptions::TypesTextSearchOptionsRowType as TextSearchOptions,
				TextSearchQuery::TypesTextSearchQueryRowType as TextSearchQuery,
			},
		},
	},
	dev_log,
};

/// Degradation accounting for bounded text search under `ReactorBestEffort`.
///
/// The result shape stays the JSON array of `FileMatch` objects, so existing
/// callers keep working; a timeout that returns a partial page is marked by
/// the `timed_out`/`partial` counters and a `Timeout` gap carrying
/// `partial: true`, the retained file count and elapsed time.
#[cfg(feature = "ReactorBestEffort")]
pub mod Degradation {
	use std::{
		sync::{
			Mutex,
			MutexGuard,
			OnceLock,
			atomic::{AtomicBool, Ordering},
		},
		time::{Duration, Instant},
	};

	use ::Hosted::Execution::BestEffort::{Metrics::Metrics, Outcome::Outcome};
	use ::Reactor::Ring::Ring;

	/// Maximum gap entries retained by the bounded ring.
	pub const GAP_CAPACITY: usize = 64;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT: usize = 160;

	/// Why a search degradation gap was recorded.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum GapKind {
		/// The walk hit `timeout_ms` and returned a partial page.
		Timeout,

		/// The walk stopped at a cooperative cancellation flag.
		Cancelled,

		/// The blocking walk task failed (`JoinError`).
		WalkFailed,

		/// One file could not be searched; the rest of the walk continued.
		FileError,

		/// A `sky://search/progress` event could not be emitted.
		ProgressEmitFailed,
	}

	impl GapKind {
		/// The lowercase label of this gap kind.
		pub const fn as_str(self) -> &'static str {
			match self {
				Self::Timeout => "timeout",

				Self::Cancelled => "cancelled",

				Self::WalkFailed => "walk-failed",

				Self::FileError => "file-error",

				Self::ProgressEmitFailed => "progress-emit-failed",
			}
		}
	}

	impl std::fmt::Display for GapKind {
		fn fmt(
			&self,

			Formatter: &mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str(self.as_str())
		}
	}

	/// One bounded search degradation record.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Why the gap was recorded.
		pub kind: GapKind,

		/// Search pattern (clipped).
		pub pattern: String,

		/// Caller-supplied progress correlation id, when present.
		pub client_id: Option<String>,

		/// Whether the returned result is an incomplete page.
		pub partial: bool,

		/// Retained/emitted file count at the failure boundary.
		pub files: usize,

		/// Elapsed search time in milliseconds (zero when not measured).
		pub elapsed_ms: u64,

		/// Human-readable detail (clipped).
		pub detail: String,

		/// Monotonic per-process gap sequence.
		pub sequence: u64,
	}

	/// Owned diagnostic snapshot of bounded text search degradation.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters (`degraded` partial/file fallbacks,
		/// `skipped` cancellations, `failed` walk/progress failures).
		pub metrics: Metrics,

		/// Searches that hit `timeout_ms` and returned a partial page.
		pub timed_out: u64,

		/// Searches marked partial because of a timeout.
		pub partial: u64,

		/// Searches stopped by cooperative cancellation.
		pub cancelled: u64,

		/// Walk tasks that failed with a `JoinError`.
		pub walk_failed: u64,

		/// Per-file search errors that were skipped.
		pub file_errors: u64,

		/// Progress events that could not be emitted.
		pub progress_emit_failed: u64,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted: u64,

		/// Retained gap entries, oldest-first.
		pub last_gaps: Vec<Gap>,
	}

	/// Locked counters and the bounded gap ring.
	struct State {
		metrics: Metrics,

		timed_out: u64,

		partial: u64,

		cancelled: u64,

		walk_failed: u64,

		file_errors: u64,

		progress_emit_failed: u64,

		gaps: Ring<Gap>,

		gap_sequence: u64,
	}

	/// Process-wide or locally owned search degradation diagnostics.
	pub struct Recorder {
		state: Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded gap ring.
		pub fn New() -> Self {
			Self {
				state: Mutex::new(State {
					metrics: Metrics::new(),

					timed_out: 0,

					partial: 0,

					cancelled: 0,

					walk_failed: 0,

					file_errors: 0,

					progress_emit_failed: 0,

					gaps: Ring::new(GAP_CAPACITY),

					gap_sequence: 0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every text search.
		pub fn Shared() -> &'static Self {
			static SHARED: OnceLock<Recorder> = OnceLock::new();

			SHARED.get_or_init(Self::New)
		}

		/// Lock the state, recovering from a poisoned mutex without panicking.
		fn Lock(&self) -> MutexGuard<'_, State> {
			match self.state.lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			}
		}

		/// Append one bounded gap with clipped text fields.
		fn PushGap(State: &mut State, Gap: Gap) {
			let _ = State.gaps.push(Gap);
		}

		/// Record a walk that hit its deadline and returned a partial page.
		pub fn RecordTimeout(
			&self,

			Pattern: &str,

			ClientID: Option<&str>,

			Files: usize,

			ElapsedMillis: u64,

			Detail: &str,
		) {
			let mut State = self.Lock();

			State.timed_out = State.timed_out.saturating_add(1);

			State.partial = State.partial.saturating_add(1);

			State.metrics.record(&Outcome::Degraded {
				value: (),

				fallback: "partial results returned after timeout".to_string(),
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			Self::PushGap(
				&mut State,
				Gap {
					kind: GapKind::Timeout,

					pattern: Clip(Pattern, TEXT_LIMIT),

					client_id: ClientID.map(|Each| Clip(Each, TEXT_LIMIT)),

					partial: true,

					files: Files,

					elapsed_ms: ElapsedMillis,

					detail: Clip(Detail, TEXT_LIMIT),

					sequence: Sequence,
				},
			);
		}

		/// Record a walk stopped by cooperative cancellation.
		pub fn RecordCancelled(&self, Pattern: &str, Files: usize) {
			let mut State = self.Lock();

			State.cancelled = State.cancelled.saturating_add(1);

			State.metrics.record(&Outcome::<()>::Skipped {
				reason: "search cancelled".to_string(),
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			Self::PushGap(
				&mut State,
				Gap {
					kind: GapKind::Cancelled,

					pattern: Clip(Pattern, TEXT_LIMIT),

					client_id: None,

					partial: Files > 0,

					files: Files,

					elapsed_ms: 0,

					detail: "search stopped at a cooperative cancellation flag"
						.to_string(),

					sequence: Sequence,
				},
			);
		}

		/// Record a blocking walk task that failed to join.
		pub fn RecordWalkFailed(&self, Pattern: &str, Detail: &str) {
			let mut State = self.Lock();

			State.walk_failed = State.walk_failed.saturating_add(1);

			State.metrics.record(&Outcome::<()>::Failed {
				error: Clip(Detail, TEXT_LIMIT),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			Self::PushGap(
				&mut State,
				Gap {
					kind: GapKind::WalkFailed,

					pattern: Clip(Pattern, TEXT_LIMIT),

					client_id: None,

					partial: true,

					files: 0,

					elapsed_ms: 0,

					detail: Clip(Detail, TEXT_LIMIT),

					sequence: Sequence,
				},
			);
		}

		/// Record one file that could not be searched; the walk continued.
		pub fn RecordFileError(&self, Pattern: &str, Path: &str, Error: &str) {
			let mut State = self.Lock();

			State.file_errors = State.file_errors.saturating_add(1);

			State.metrics.record(&Outcome::Degraded {
				value: (),

				fallback: "file skipped after search error".to_string(),
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			Self::PushGap(
				&mut State,
				Gap {
					kind: GapKind::FileError,

					pattern: Clip(Pattern, TEXT_LIMIT),

					client_id: None,

					partial: false,

					files: 0,

					elapsed_ms: 0,

					detail: Clip(&format!("{}: {}", Path, Error), TEXT_LIMIT),

					sequence: Sequence,
				},
			);
		}

		/// Record a `sky://search/progress` emit that returned an error.
		pub fn RecordProgressEmitFailed(
			&self,

			ClientID: &str,

			BatchFiles: usize,

			Error: &str,
		) {
			let mut State = self.Lock();

			State.progress_emit_failed =
				State.progress_emit_failed.saturating_add(1);

			State.metrics.record(&Outcome::<()>::Failed {
				error: Clip(Error, TEXT_LIMIT),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			Self::PushGap(
				&mut State,
				Gap {
					kind: GapKind::ProgressEmitFailed,

					pattern: String::new(),

					client_id: Some(Clip(ClientID, TEXT_LIMIT)),

					partial: false,

					files: BatchFiles,

					elapsed_ms: 0,

					detail: Clip(
						&format!(
							"progress batch of {} file(s) not emitted: {}",
							BatchFiles, Error
						),
						TEXT_LIMIT,
					),

					sequence: Sequence,
				},
			);
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics: State.metrics,

				timed_out: State.timed_out,

				partial: State.partial,

				cancelled: State.cancelled,

				walk_failed: State.walk_failed,

				file_errors: State.file_errors,

				progress_emit_failed: State.progress_emit_failed,

				gaps_evicted: State.gaps.dropped(),

				last_gaps: State.gaps.iter().cloned().collect(),
			}
		}
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty search diagnostics with the default bounded ring.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide search diagnostics shared by every text search.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide search diagnostics.
	pub fn Snapshot() -> Snapshot { Shared().Snapshot() }

	/// Check the walker's deadline and mark the search timed out when it has
	/// passed. Returns whether the walk must quit.
	pub(super) fn NoteDeadline(
		Deadline: Option<Duration>,

		Now: Duration,

		TimedOut: &AtomicBool,
	) -> bool {
		if Deadline.is_some_and(|Limit| Now >= Limit) {
			TimedOut.store(true, Ordering::Relaxed);

			true
		} else {
			false
		}
	}

	/// Clip `Value` to at most `Limit` bytes on a character boundary, appending
	/// an ellipsis when truncated.
	fn Clip(Value: &str, Limit: usize) -> String {
		if Value.len() <= Limit {
			return Value.to_string();
		}

		let mut End = Limit;

		while End > 0 && !Value.is_char_boundary(End) {
			End -= 1;
		}

		format!("{}…", &Value[..End])
	}

	/// Diagnostic entry points for the bounded search degradation recorder.
	pub mod Diagnostics {
		pub use super::{New, Recorder, Shared, Snapshot};
	}
}

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use std::{
		sync::atomic::{AtomicBool, Ordering},
		time::Duration,
	};

	use super::Degradation;

	/// The walker's deadline check marks the shared flag only when the deadline
	/// has actually passed; the recorded timeout is an explicit partial gap.
	#[test]
	fn deadline_marks_timeout_and_timeout_is_recorded_as_partial() {
		let Now = Duration::ZERO;

		let Flag = AtomicBool::new(false);

		assert!(!Degradation::NoteDeadline(
			Some(Now + Duration::from_secs(5)),
			Now,
			&Flag
		));

		assert!(!Flag.load(Ordering::Relaxed));

		assert!(!Degradation::NoteDeadline(None, Now, &Flag));

		assert!(!Flag.load(Ordering::Relaxed));

		assert!(Degradation::NoteDeadline(Some(Now), Now, &Flag));

		assert!(Flag.load(Ordering::Relaxed));

		let Recorder = Degradation::Diagnostics::New();

		Recorder.RecordTimeout(
			"needle",
			Some("client-1"),
			3,
			42,
			"search walk hit timeout_ms=5; partial page",
		);

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.timed_out, 1);

		assert_eq!(Snapshot.partial, 1);

		assert_eq!(Snapshot.metrics.degraded, 1);

		assert_eq!(Snapshot.last_gaps.len(), 1);

		let Gap = &Snapshot.last_gaps[0];

		assert_eq!(Gap.kind, Degradation::GapKind::Timeout);

		assert!(Gap.partial);

		assert_eq!(Gap.files, 3);

		assert_eq!(Gap.elapsed_ms, 42);

		assert_eq!(Gap.client_id.as_deref(), Some("client-1"));

		assert_eq!(Gap.pattern, "needle");

		assert_eq!(Degradation::GapKind::Timeout.as_str(), "timeout");
	}

	/// A cancelled search is tracked separately and never claims to be a
	/// timeout; a walk failure and a progress emit failure are failed outcomes.
	#[test]
	fn cancelled_and_failed_searches_are_tracked_separately() {
		let Recorder = Degradation::Diagnostics::New();

		Recorder.RecordCancelled("needle", 2);

		Recorder.RecordWalkFailed("needle", "blocking task panicked");

		Recorder.RecordProgressEmitFailed("client-9", 4, "renderer gone");

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.timed_out, 0);

		assert_eq!(Snapshot.partial, 0);

		assert_eq!(Snapshot.cancelled, 1);

		assert_eq!(Snapshot.walk_failed, 1);

		assert_eq!(Snapshot.progress_emit_failed, 1);

		assert_eq!(Snapshot.metrics.skipped, 1);

		assert_eq!(Snapshot.metrics.failed, 2);

		assert_eq!(Snapshot.last_gaps.len(), 3);

		assert_eq!(Snapshot.last_gaps[0].kind, Degradation::GapKind::Cancelled);

		assert!(Snapshot.last_gaps[0].partial);

		assert_eq!(
			Snapshot.last_gaps[1].kind,
			Degradation::GapKind::WalkFailed
		);

		assert_eq!(
			Snapshot.last_gaps[2].kind,
			Degradation::GapKind::ProgressEmitFailed
		);

		assert_eq!(Snapshot.last_gaps[2].files, 4);
	}

	/// The gap ring stays bounded, evicted gaps are counted, and per-file
	/// errors keep incrementing the counter without growing memory.
	#[test]
	fn gap_ring_is_bounded_and_file_errors_are_counted() {
		let Recorder = Degradation::Diagnostics::New();

		let Extra = 12u64;

		for Index in 0..(Degradation::GAP_CAPACITY as u64 + Extra) {
			Recorder.RecordFileError(
				"needle",
				&format!("C:/workspace/file-{Index}.ts"),
				"permission denied",
			);
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(
			Snapshot.file_errors,
			Degradation::GAP_CAPACITY as u64 + Extra
		);

		assert_eq!(Snapshot.metrics.degraded, Snapshot.file_errors);

		assert_eq!(Snapshot.last_gaps.len(), Degradation::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, Extra);

		assert_eq!(Snapshot.last_gaps[0].kind, Degradation::GapKind::FileError);
	}

	/// Local diagnostics are independent, and the process-wide snapshot is
	/// reachable through the module-level convenience.
	#[test]
	fn local_diagnostics_are_independent_of_the_process_snapshot() {
		let First = Degradation::Diagnostics::New();

		let Second = Degradation::Diagnostics::New();

		First.RecordTimeout("needle", None, 1, 7, "timed out");

		assert_eq!(First.Snapshot().timed_out, 1);

		assert_eq!(Second.Snapshot().timed_out, 0);

		assert!(Second.Snapshot().last_gaps.is_empty());

		assert_eq!(
			Degradation::Snapshot(),
			Degradation::Diagnostics::Shared().Snapshot()
		);
	}
}