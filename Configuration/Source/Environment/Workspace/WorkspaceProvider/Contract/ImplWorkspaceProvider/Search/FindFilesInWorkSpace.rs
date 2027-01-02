//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::Search::FindFilesInWorkSpace: finds files in the workspace matching the specified query

/// Finds files in the workspace matching the specified query.
///
/// Uses `ignore::WalkBuilder::build_parallel()` to walk every
/// registered workspace folder on OS threads, respecting
/// `.gitignore` / `.ignore` / `.git/info/exclude` when
/// `UseIgnoreFiles` is true. Matches each entry's relative path
/// against `IncludePatternDTO` (glob), filters hidden entries via
/// `.hidden(true)`, and follows symlinks only when `FollowSymlinks`
/// is true. Returns `file://` URIs capped at `MaxResults` (default
/// 10_000); results are not deduplicated across overlapping roots.
///
/// `IncludePatternDTO` accepts:
///   - String: bare glob (`"**/*.rs"`)
///   - `{ pattern: "..." }`: structured form
///   - `{ base, pattern }`: VS Code RelativePattern shape (base restricts
///     the walk to that subfolder; falls back to all workspace folders if
///     `base` doesn't resolve to a known folder)
///
/// `ExcludePatternDTO` follows the same shapes; null/missing
/// disables the exclude phase.
///
/// # Errors
///
/// Returns `Error_Common::Enum::InvalidArgument` for an invalid include or
/// exclude glob, and `Error_Common::Enum::Unknown` if the result buffer has
/// outstanding references.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	IncludePatternDTO: Value,

	ExcludePatternDTO: Option<Value>,

	MaxResults: Option<usize>,

	UseIgnoreFiles: bool,

	FollowSymlinks: bool,
) -> Result<Vec<Url>, Error_Common::ErrorCommon> {

	dev_log!(
		"workspaces",

		"[WorkspaceProvider] FindFilesInWorkSpace called"
	);

	let IncludePattern = match ExtractGlobPattern::Fn(&IncludePatternDTO) {
		Some(P) if !P.is_empty() => P,

		_ => {
			dev_log!(
				"workspaces",

				"[FindFilesInWorkSpace] empty include pattern → []"
			);

			return Ok(Vec::new());
		},
	};

	// Diagnostic: capture the actual include pattern + the input
	// DTO shape so the log makes the "every findFiles returns 0"
	// pattern debuggable. The pattern is the most common source
	// of zero-results - VS Code's internal callers sometimes pass
	// a `RelativePattern` whose `pattern` is `**/*.json` plus a
	// `base` that doesn't intersect any workspace folder, which
	// silently falls through to the all-folders walk but with a
	// pattern like `/**/*.json` (leading slash) that globset
	// then fails to match against the relative paths produced by
	// `Path.strip_prefix(...)`.
	dev_log!(
		"workspaces",

		"[FindFilesInWorkSpace] include={} dto_shape={}",

		IncludePattern,

		if IncludePatternDTO.is_string() {
			"string"
		} else if IncludePatternDTO.is_object() {
			"object"
		} else if IncludePatternDTO.is_null() {
			"null"
		} else {
			"other"
		}
	);

	let ExcludePattern = ExcludePatternDTO
		.as_ref()
		.and_then(ExtractGlobPattern::Fn)
		.filter(|P| !P.is_empty());

	let Cap = MaxResults.unwrap_or(10_000).max(1);

	let IncludeMatcher = GlobBuilder::new(&IncludePattern)
		.literal_separator(false)
		.build()
		.map(|G| G.compile_matcher())
		.map_err(|Error| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "IncludePattern".into(),
				Reason: Error.to_string(),
			}
		})?;

	let ExcludeMatcher = match &ExcludePattern {
		Some(P) => {
			Some(
				GlobBuilder::new(P)
					.literal_separator(false)
					.build()
					.map(|G| G.compile_matcher())
					.map_err(|Error| {
						Error_Common::ErrorCommon::InvalidArgument {
							ArgumentName: "ExcludePattern".into(),
							Reason: Error.to_string(),
						}
					})?,
			)
		},

		None => None,
	};

	// Optional `base` from a RelativePattern restricts the walk to
	// a subfolder. Resolved against any registered workspace
	// folder; if it doesn't match, walk all folders (matches
	// VS Code's behaviour).
	let RestrictBase = ExtractRelativeBase::Fn(&IncludePatternDTO);

	let Folders: Vec<PathBuf> = Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.iter()
		.filter_map(|Folder| Folder.URI.to_file_path().ok())
		.collect();

	// An explicit RelativePattern `base` (folder query root) is an
	// authoritative walk root even when Mountain's workspace folders are
	// empty or unsynced (a `?folder=` launch opens a folder the renderer
	// passes in `folderQueries`). Without a base, empty workspace folders
	// still return no results.
	let WalkRoots: Vec<PathBuf> = match &RestrictBase {
		Some(Base) => {
			let BasePath = PathBuf::from(Base);

			if BasePath.exists()

				|| Folders.iter().any(|F| {
					BasePath.starts_with(F) || F.starts_with(&BasePath)
				}) {
				vec![BasePath]
			} else {
				Folders.clone()
			}
		},

		None => Folders.clone(),
	};

	if WalkRoots.is_empty() {
		dev_log!(
			"workspaces",

			"[FindFilesInWorkSpace] no workspace folders → []"
		);

		return Ok(Vec::new());
	}

	// Cache lookup: return a clone of the stored result when the same
	// (folders, include, exclude, cap, flags) tuple was walked within
	// the TTL window. The workbench fires findFiles repeatedly during
	// Cmd+P typing - serving the second-and-later calls from cache
	// drops the per-keystroke latency from "walk the tree" to a
	// BBTreeMap lookup.
	let CacheKey = FindFilesCacheKey {
		Cap,

		Exclude: ExcludePattern.clone(),

		Folders: WalkRoots.clone(),

		FollowSymlinks,

		Include: IncludePattern.clone(),

		RestrictBase: RestrictBase.clone(),

		UseIgnoreFiles,
	};

	match FindFilesCacheGet(&CacheKey) {
		Some(Cached) => {
			dev_log!(
				"workspaces",

				"[FindFilesInWorkSpace] cache hit → {} match(es)",

				Cached.len()
			);

			return Ok(Cached);
		},

		None => {},
	}

	// Single-flight: if another caller is already walking for this
	// exact key, register as a follower and await the leader's
	// completion notify, then read the freshly-populated cache.
	// Otherwise we ARE the leader and proceed with the walk; on
	// completion we wake all waiters.
	// Lock-scope is restructured into an enum return so the
	// std::sync::MutexGuard is fully dropped BEFORE any `.await`
	// in either branch - otherwise the future is `!Send` and
	// tokio refuses to spawn it across worker threads.
	enum SingleFlightRole {
		Follower(Arc<Notify>),

		Leader(Arc<Notify>),
	}

	let LeaderNotify = Arc::new(Notify::new());

	let LeaderNotify: Arc<Notify> = match {
		let Eliminated: SingleFlightRole = {
			let Existing = match FindFilesInFlight().lock() {
				Ok(mut Guard) => {
					match Guard.get(&CacheKey) {
						Some(Existing) => Some(Existing.clone()),

						None => {
							let _ = Guard.insert(
								CacheKey.clone(),

								LeaderNotify.clone(),
							);

							None
						},
					}
				},

				Err(_) => None,
			};

			match Existing {
				Some(Existing) => SingleFlightRole::Follower(Existing),

				None => SingleFlightRole::Leader(LeaderNotify),
			}
		};

		Eliminated
	} {
		SingleFlightRole::Follower(WaitNotify) => {
			dev_log!(
				"workspaces",

				"[FindFilesInWorkSpace] singleflight wait - leader walk \
				 in progress for include={}",
				IncludePattern
			);

			WaitNotify.notified().await;

			return Ok(M!(FindFilesCacheGet(&CacheKey) |> Default));
		},

		SingleFlightRole::Leader(N) => N,
	};

	// Defensive: if anything between here and the cache-put panics
	// or returns Err, waiters would block forever. Guard with a
	// drop-time notify-and-remove via a small RAII helper.
	struct LeaderGuard {
		Key: FindFilesCacheKey,

		Notify: Arc<Notify>,

		Completed: bool,
	}

	impl Drop for LeaderGuard {
		fn drop(&mut self) {
			if !self.Completed {
				if let Ok(mut Guard) = FindFilesInFlight().lock() {
					let _ = Guard.remove(&self.Key);
				}

				self.Notify.notify_waiters();
			}
		}
	}

	let mut Leader = LeaderGuard {
		Completed: false,

		Key: CacheKey.clone(),

		Notify: LeaderNotify,
	};

	let Results: Arc<Mutex<Vec<Url>>> =
		Arc::new(Mutex::new(Vec::with_capacity(Cap.min(1024))));

	let Cap = Cap;

	for Root in WalkRoots {
		if M!(Locked(Results)).len() >= Cap {
			break;
		}

		let RootForRel = Root.clone();

		let IncludeMatcher = IncludeMatcher.clone();

		let ExcludeMatcher = ExcludeMatcher.clone();

		let ResultsArc = Results.clone();

		let mut Builder = WalkBuilder::new(&Root);

		Builder
			.standard_filters(UseIgnoreFiles)
			.git_ignore(UseIgnoreFiles)
			.git_global(UseIgnoreFiles)
			.git_exclude(UseIgnoreFiles)
			.ignore(UseIgnoreFiles)
			.parents(UseIgnoreFiles)
			.follow_links(FollowSymlinks)
			.hidden(true);

		Builder.build_parallel().run(|| {
			let RootForRel = RootForRel.clone();

			let IncludeMatcher = IncludeMatcher.clone();

			let ExcludeMatcher = ExcludeMatcher.clone();

			let ResultsArc = ResultsArc.clone();

			Box::new(move |EntryResult| {
				if ResultsArc
					.lock()
					.unwrap_or_else(Hosted::Poison::Recover::Fn)
					.len()

					>= Cap
				{
					return ignore::WalkState::Quit;
				}

				let Entry = M!(Take_Ok_Or(
					EntryResult,

					E,

					_,

					return ignore::WalkState::Continue
				));

				if !Entry.file_type().map(|T| T.is_file()).unwrap_or(false)

				{
					return ignore::WalkState::Continue;
				}

				let Path = Entry.path();

				let Relative = match Path.strip_prefix(&RootForRel) {
					Ok(R) => Spatial::Path::Slash::Fn(&R.to_string_lossy()),
					Err(_) => M!(Path |> Lossy),
				};

				match &ExcludeMatcher {
					Some(Excl) => {
						if Excl.is_match(&Relative) {
							return ignore::WalkState::Continue;
						}
					},

					None => {},
				}

				if !IncludeMatcher.is_match(&Relative) {
					return ignore::WalkState::Continue;
				}

				match Url::from_file_path(Path) {
					Ok(FileURL) => {
						let mut Guard = M!(Take_Ok_Or(
							ResultsArc.lock(),

							G,

							_,

							return ignore::WalkState::Quit
						));

						if Guard.len() < Cap {
							Guard.push(FileURL);
						}

						if Guard.len() >= Cap {
							return ignore::WalkState::Quit;
						}
					},

					Err(_) => {},
				}

				ignore::WalkState::Continue
			})
		});
	}

	// The ignore walker is parallel, so its push order is scheduling order;
	// sort the final URI list so callers and the cache see a deterministic
	// result.
	let mut Final = Arc::try_unwrap(Results)
		.map_err(|_| {
			Error_Common::ErrorCommon::Unknown {
				Description: "FindFilesInWorkSpace: result Arc had \
				             outstanding refs"
					.into(),
			}
		})?
		.into_inner()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Final.sort_by(|A, B| A.as_str().cmp(B.as_str()));

	// Overlapping walk roots (multi-root workspaces, a `base` that is
	// nested inside a folder) can yield the same file twice; collapse
	// duplicates after the sort so callers see one URI per file.
	Final.dedup_by(|A, B| A.as_str() == B.as_str());

	dev_log!(
		"workspaces",

		"[FindFilesInWorkSpace] returned {} match(es) include={} \
		 exclude={:?} roots={}",
		Final.len(),

		IncludePattern,

		ExcludePattern,

		CacheKey.Folders.len()
	);

	FindFilesCachePut(CacheKey.clone(), Final.clone());

	// Successful walk + cache put: clear the in-flight entry and
	// wake any followers BEFORE the LeaderGuard drop fires so
	// followers see `Completed=true` and skip the drop-time
	// fallback path.
	{
		if let Ok(mut Guard) = FindFilesInFlight().lock() {
			let _ = Guard.remove(&CacheKey);
		}

		Leader.Notify.notify_waiters();

		Leader.Completed = true;
	}

	Ok(Final)
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey::CacheFindFilesCacheKey as FindFilesCacheKey;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCachePut::Fn as FindFilesCachePut;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheGet::Fn as FindFilesCacheGet;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocationTimeoutMilliseconds::Const as SearchInvocationTimeoutMilliseconds;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::OpenSearchInvocation::Fn as OpenSearchInvocation;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SearchSessionGuard::SessionSearchSessionGuard as SearchSessionGuard;

use crate::Environment::Workspace::WorkspaceProvider::Search::Session::SettleSearchInvocation::Fn as SettleSearchInvocation;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchGlobMap::Fn as SearchGlobMap;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchFolderQueries::Fn as SearchFolderQueries;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchCacheKey::Fn as SearchCacheKey;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::FileSearchURLs::Fn as FileSearchURLs;

use crate::Environment::Workspace::WorkspaceProvider::Search::Queries::TextSearchMatches::Fn as TextSearchMatches;

use crate::Environment::Workspace::WorkspaceProvider::Registration::SearchRegistration::Fn as SearchRegistration;

use crate::Environment::Workspace::WorkspaceProvider::Registration::URIStartsWithFolder::Fn as URIStartsWithFolder;

use crate::Environment::Workspace::WorkspaceProvider::Cache::FindFilesInFlight::Fn as FindFilesInFlight;

use crate::Environment::Workspace::WorkspaceProvider::Trust::PersistWorkspaceTrust::Fn as PersistWorkspaceTrust;

use crate::Environment::Workspace::WorkspaceProvider::Trust::ApplyWorkspaceTrustBridge::Fn as ApplyWorkspaceTrustBridge;

use crate::Environment::Workspace::WorkspaceProvider::Trust::NotifyWorkspaceTrustTransition::Fn as NotifyWorkspaceTrustTransition;

use crate::Environment::Workspace::WorkspaceProvider::Documents::WorkspaceDocumentText::Fn as WorkspaceDocumentText;

use crate::Environment::Workspace::WorkspaceProvider::Documents::TextDiffChanges::Fn as TextDiffChanges;

use crate::Environment::Workspace::WorkspaceProvider::Documents::DecodeContentBytes::Fn as DecodeContentBytes;

use crate::Environment::Workspace::WorkspaceProvider::Documents::DecodeWithEncoding::Fn as DecodeWithEncoding;

use bbtree::unsync::BBTreeSet;
