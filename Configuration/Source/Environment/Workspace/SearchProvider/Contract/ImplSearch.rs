//! # LibraryMountain::Environment::Workspace::SearchProvider::Contract::ImplSearch: runs a text search over the open workspace folders and returns the engine-emitted page `{ files: FileMatch[], limitHit, messages }`

// `ReactorSearch`: bounded top-K collection, incremental progress and the
// bounded admission lane live in `ImplSearch/Reactor.rs`; the default
// full-collect implementation below stays unchanged when the gate is off.
#[cfg(feature = "ReactorSearch")]
mod Reactor;

#[cfg(not(feature = "ReactorSearch"))]
#[async_trait]
impl Search::WorkbenchSearch for MountainEnvironment {
	/// Runs a text search over the open workspace folders and returns the
	/// engine-emitted page `{ files: FileMatch[], limitHit, messages }`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the pattern is empty or fails to
	/// compile, when an include/exclude glob is invalid, and propagates query
	/// deserialisation errors.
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

		// Pagination is applied after the deterministic resource sort below.
		// Do not cap the walk at `max_results + offset` in completion order:
		// the parallel walk appends files in completion order, so an early
		// cap would drop files that sort onto the requested page.

		let MaxFileSize = Options.max_file_size;

		let TimeoutMs = Options.timeout_ms;

		let BeforeContext = Options.before_context.unwrap_or(0);

		let AfterContext = Options.after_context.unwrap_or(0);

		// Captured before the walk starts so the engine can report a deadline
		// stop as `limitHit` plus a user-visible message.
		let SearchStarted = Clock.Uptime();

		let AllMatches = Arc::new(Mutex::new(SearchResults::default()));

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

		// Cooperative cancellation: the wire handler registered a flag
		// under `__searchID` before calling us. The walker polls it per
		// entry - this is the only mechanism that can stop the
		// synchronous parallel walk mid-flight (task aborts only land at
		// await points).
		let CancelFlag: Option<Cancellation> =
			Options.search_id.and_then(|ID| {
				self.ApplicationState
					.Feature
					.SearchCancellationFlags
					.read(&ID, |_, F| F.clone())
			});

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

				Some(
					Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,
						async move {
							let mut Emitted = 0usize;

							loop {
								tokio::time::sleep(
									std::time::Duration::from_millis(200),
								)
								.await;

								let Batch: Vec<Value> = {
									let Guard = match Matches.lock() {
										Ok(Guard) => Guard,

										Err(Poisoned) => Poisoned.into_inner(),
									};

									let New: Vec<Value> = Guard
										.Files
										.iter()
										.skip(Emitted)
										.map(|Each| json!(Each))
										.collect();

									Emitted = Guard.Files.len();

									New
								};

								if !Batch.is_empty() {
									let _ = crate::IPC::SkyEmit::LogSkyEmit(
										&Handle,
										"sky://search/progress",
										json!({ "clientID": ClientID, "files": Batch }),
									);
								}

								if Done
									.load(std::sync::atomic::Ordering::Relaxed)
								{
									break;
								}
							}

							let Batch: Vec<Value> = {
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
								let _ = crate::IPC::SkyEmit::LogSkyEmit(
									&Handle,
									"sky://search/progress",
									json!({ "clientID": ClientID, "files": Batch }),
								);
							}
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
									Clock.Uptime().saturating_add(
										std::time::Duration::from_millis(Ms),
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

		let FinalMatches: Vec<FileMatch> =
			FinalMatches.into_iter().skip(Offset).take(MaxResults).collect();

		// The engine reports its own limit state: the page is full when it has
		// exactly `max_results` files, and a walk that stopped at its deadline
		// (or at a cooperative cancellation) returns a bounded partial page
		// with a user-visible message. The boundary only marshals these fields.
		let DeadlineReached = TimeoutMs.is_some_and(|Ms| {
			Clock.Uptime().saturating_sub(SearchStarted)
				>= std::time::Duration::from_millis(Ms)
		});

		let LimitHit = FinalMatches.len() >= MaxResults || DeadlineReached;

		let Messages: Vec<String> = if DeadlineReached {
			vec![format!(
				"search stopped at timeout_ms={:?} after returning {} file(s)",
				TimeoutMs,
				FinalMatches.len()
			)]
		} else {
			Vec::new()
		};

		let Outcome =
			SearchOutcome::Of(FinalMatches.clone(), LimitHit, Messages);

		let TotalLineMatches: usize =
			FinalMatches.iter().map(|F| F.matches.len()).sum();

		dev_log!(
			"search",
			"[SearchProvider] returned {} files / {} line-matches for \
			 pattern={:?}",
			FinalMatches.len(),
			TotalLineMatches,
			Query.pattern
		);

		Ok(json!(Outcome))
	}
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
use Hosted::Time::Scope::Scope as Cancellation;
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
	Helpers::Folder_Path::Fn as Folder_Path,
	Types::{
		FileMatch::TypesFileMatchRowType as FileMatch,
		PerFileSink::TypesPerFileSink as PerFileSink,
		SearchOutcome::TypesSearchOutcomeRow as SearchOutcome,
		SearchResults::TypesSearchResultsRow as SearchResults,
		TextSearchOptions::TypesTextSearchOptionsRowType as TextSearchOptions,
		TextSearchQuery::TypesTextSearchQueryRowType as TextSearchQuery,
	},
};
use crate::dev_log;
