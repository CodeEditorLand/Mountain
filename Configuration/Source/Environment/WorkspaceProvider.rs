//! # LibraryMountain::Environment::WorkspaceProvider: workspace and edit provider traits
//!
//! ## Contract
//!
//! - `Workspace::Provider::Trait for MountainEnvironment`: folder enumeration,
//!   URI matching, workspace trust, `FindFilesInWorkSpace` (bounded cache with
//!   2.5 s TTL and single-flight dedup) and `OpenFile`.
//! - `Workspace::EditApplier::Trait for MountainEnvironment`: emits
//!   `sky://editor/applyEdits` per URI and splices edits to disk for URIs not
//!   in the document mirror.
//! - `ClearFindFilesCache()`: drops every cached find-files result.
//! - `MUST NOT` hold a `std::sync::MutexGuard` across an `.await` in
//!   `FindFilesInWorkSpace` (single-flight role is resolved before awaiting).
//! - Refuses an empty include pattern or no workspace folders with
//!   `Ok(vec![])`, an invalid glob with `Error_Common::Enum::InvalidArgument`
//!   (mechanism: `GlobBuilder` `Result`/`map_err`), and an `OpenFile` emit
//!   failure with `UserInterfaceInteraction`.
//! - `IsWorkSpaceTrusted` and `RequestWorkSpaceTrust` hydrate an explicit
//!   persisted decision for the current workspace from global storage (key
//!   `workspace.trust.<workspaceIdentifier>`) before answering; a persisted
//!   `false` overrides the default trust flag.
//! - `RequestWorkSpaceTrust` returns `Ok(true)` immediately when the workspace
//!   is already trusted; otherwise it prompts through
//!   `UserInterface::Provider::Trait::ShowMessage` with the caller's `message`
//!   and `buttons` (defaulting to "Trust Workspace" / "Don't Trust"), stores
//!   the answer through `WorkspaceState::SetTrustStatus`, persists it to
//!   global memento storage, emits `sky://workspace/trustChanged` and returns
//!   it. A dismissed prompt is `false`; a prompt failure propagates as
//!   `UserInterfaceInteraction`.
//! - The extended `workspace` surface is backed where state exists:
//!   `GetWorkSpaceFile` and `GetRootPath` derive from the folder/config state,
//!   `GetTextDocuments` serialises the open-document mirror,
//!   `GetWorkSpaceFolder`/`AsRelativePath` use folder-boundary matching,
//!   `IsResourceTrusted` answers from workspace trust,
//!   `FindTextInFiles` delegates to `Search::Trait::TextSearch`,
//!   `CreateFileSystemWatcher` registers through
//!   `FileSystem::Watcher::Trait::RegisterWatcher`, and
//!   `UpdateWorkspaceFolders` replaces a folder range through
//!   `WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify`.
//! - `RegisterFileSystemProvider` delegates to
//!   `FileSystem::Provider::Trait::RegisterFileSystemProvider`, which records
//!   the scheme → handle/capabilities entry in
//!   `Environment::FileSystemProvider::Registry`; the workspace trait has no
//!   unregister counterpart (`UnregisterFileSystemProvider` lives on
//!   `FileSystem::Provider::Trait`).
//!
//! ## Limits
//!
//! - Trust persistence covers the workspace as a whole (not individual
//!   resources): the decision is stored under a workspace-identifier key in
//!   global memento storage and is written through the debounced storage
//!   path. No workspace (`NO_WORKSPACE`) stores no decision.
//! - Hydration happens when a workspace-trust provider method runs, not
//!   eagerly at boot; before the first call, readers of
//!   `WorkspaceState::GetTrustStatus` see the default flag.
//! - `GetWorkSpaceFolderInfo` matches by URI path boundary (a trailing `/`
//!   after the folder URI, case-insensitive on Windows), not by resolving `..`
//!   segments or comparing filesystem canonical paths.
//! - `FindFilesInWorkSpace` deduplicates results by URI string after sorting,
//!   so overlapping walk roots yield one entry per file.
//! - `ApplyWorkSpaceEdit` reports per-URI disk failures through `Ok(false)`
//!   rather than an `Err`.
//! - `IsResourceTrusted` is workspace-level, not per-resource; tunnel methods
//!   and the remaining provider-registration family (text-document content,
//!   task, notebook serializer, search, tunnel, timeline and related
//!   providers) keep the trait's honest `NotImplemented` defaults. Only
//!   `RegisterFileSystemProvider` is wired.
//! - `CreateFileSystemWatcher` ignores the per-kind ignore flags and always
//!   registers a recursive watcher; its numeric handle is allocated from the
//!   provider-handle counter.

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	DTO::Struct,
	Error::Common as Error_Common,
	FileSystem::Watcher::Trait as _,
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;

use super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
	Utility::TextEdit::{ComputeLineOffsets, LinePosToOffset},
};
use crate::{
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	Environment::Utility::GlobPattern::{
		ExtractGlobPattern,
		ExtractRelativeBase,
	},
	dev_log,
};

/// Process-wide bounded cache for `FindFilesInWorkSpace`. Cache key folds
/// every input that influences the walk; TTL is short so we never serve
/// a stale result after a file-system mutation. Entry budget is small
/// to bound memory across many workspace folders + glob shapes.
///
/// Because: the workbench's `ISearchService` fires `findFiles` per-keystroke
/// during Cmd+P fuzzy match (typically 5-10 calls in 200 ms) AND per
/// breadcrumb / quick-pick refresh; each walk traverses tens of thousands of
/// files, so a cache lookup short-circuits all but the first walk in a burst.
const FindFilesCacheTTL:Duration = Duration::from_millis(2500);

/// Maximum number of cached find-files results before eviction.
const FindFilesCacheCapacity:usize = 128;

/// Cache key for one find-files walk.
#[derive(Hash, Eq, PartialEq, PartialOrd, Ord, Clone)]
struct FindFilesCacheKey {
	/// Resolved walk roots.
	Folders:Vec<PathBuf>,

	/// Include glob source.
	Include:String,

	/// Optional exclude glob source.
	Exclude:Option<String>,

	/// Result cap.
	Cap:usize,

	/// Whether ignore files were honoured.
	UseIgnoreFiles:bool,

	/// Whether symlinks were followed.
	FollowSymlinks:bool,

	/// Optional `base` restriction from a `RelativePattern`.
	RestrictBase:Option<String>,
}

/// Cached find-files result with its store time.
struct FindFilesCacheEntry {
	/// Returned file URIs.
	Result:Vec<Url>,

	/// Instant the entry was inserted.
	StoredAt:Instant,
}

/// Returns the process-wide find-files cache map.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`FindFilesCacheKey` holds `Vec<PathBuf>`/`String`), so the map lives
/// behind a `std::sync::Mutex` (the same class fixed in Grove/Cache/Air). The
/// lock is never held across an `.await`.
fn FindFilesCache()
-> &'static Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>> {
	static Cache:OnceLock<
		Mutex<BBTreeMap<FindFilesCacheKey, FindFilesCacheEntry>>,
	> = OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Insert into the cache with simple bounded-size eviction. When the
/// table reaches capacity it first drops expired entries, then if still at
/// capacity drops half the remaining entries in scan order; this avoids
/// tracking access order per entry while keeping memory bounded under
/// sustained workbench traffic.
fn FindFilesCachePut(Key:FindFilesCacheKey, Result:Vec<Url>) {
	let Ok(mut Cache) = FindFilesCache().lock() else {
		return;
	};

	if Cache.len() >= FindFilesCacheCapacity {
		let Cutoff = Instant::now() - FindFilesCacheTTL;

		Cache.retain(|_, V| V.StoredAt > Cutoff);

		if Cache.len() >= FindFilesCacheCapacity {
			let DropCount = Cache.len() / 2;

			let DropKeys:Vec<FindFilesCacheKey> =
				Cache.keys().take(DropCount).cloned().collect();

			for K in DropKeys {
				Cache.remove(&K);
			}
		}
	}

	let _ = Cache
		.insert(Key, FindFilesCacheEntry { Result, StoredAt:Instant::now() });
}

/// Returns a cached result when present and not older than
/// `FindFilesCacheTTL`.
fn FindFilesCacheGet(Key:&FindFilesCacheKey) -> Option<Vec<Url>> {
	FindFilesCache().lock().ok()?.get(Key).and_then(|Entry| {
		(Entry.StoredAt.elapsed() <= FindFilesCacheTTL)
			.then(|| Entry.Result.clone())
	})
}

/// Drop every cached find-files result. Callers: workspace folder
/// add/remove (`UpdateWorkSpaceFolders`), file system watcher events
/// from Mountain's notifier, explicit refresh from the renderer.
/// Cache holds for at most `FindFilesCacheTTL` anyway, so missing
/// an invalidation point here is bounded latency, not correctness.
pub fn ClearFindFilesCache() {
	if let Ok(mut Cache) = FindFilesCache().lock() {
		Cache.clear();
	}
}

/// Returns true when `Candidate` is `Folder` itself or a URI nested under it.
///
/// Matching by string prefix alone treats `file:///work/app2` as inside
/// `file:///work/app`; requiring a `/` boundary (or an exact match) fixes
/// that. Windows file URIs are compared case-insensitively because drive
/// letters and path casing vary between producers.
fn URIStartsWithFolder(Candidate:&Url, Folder:&Url) -> bool {
	if Candidate == Folder {
		return true;
	}

	let FolderText = Folder.as_str().trim_end_matches('/');

	let Prefix = format!("{}/", FolderText);

	if cfg!(windows) {
		Candidate.as_str().to_lowercase().starts_with(&Prefix.to_lowercase())
	} else {
		Candidate.as_str().starts_with(&Prefix)
	}
}

/// Single-flight registry: keys with a walk currently in progress
/// share the same `Notify` so concurrent callers awaiting the same
/// `(folders, include, exclude, cap, flags)` don't each kick off
/// their own filesystem walk.
///
/// Because: a prior session logged 1023 `findFiles` calls during one
/// extension boot with a ~67% cache hit rate; the misses fired before the
/// first walker for a given key populated the cache, so each re-walked the
/// same tree. The leader walks once, followers await and read the cache.
fn FindFilesInFlight()
-> &'static Mutex<BBTreeMap<FindFilesCacheKey, Arc<Notify>>> {
	static InFlight:OnceLock<Mutex<BBTreeMap<FindFilesCacheKey, Arc<Notify>>>> =
		OnceLock::new();

	InFlight.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Prefix of the global-memento key that stores an explicit trust decision for
/// one workspace; the workspace identifier is appended.
const WorkspaceTrustStoragePrefix:&str = "workspace.trust.";

/// Returns the global-memento key that persists the current workspace's
/// explicit trust decision, or `None` when no workspace is open.
fn WorkspaceTrustStorageKey(
	Environment:&MountainEnvironment,
) -> Option<String> {
	match Environment.ApplicationState.GetWorkSpaceIdentifier() {
		Ok(Identifier) if Identifier != "NO_WORKSPACE" => {
			Some(format!("{}{}", WorkspaceTrustStoragePrefix, Identifier))
		},

		_ => None,
	}
}

/// Reads the persisted trust decision for the current workspace, if one was
/// stored. Storage failures are logged and treated as "no decision".
async fn LoadPersistedWorkspaceTrust(
	Environment:&MountainEnvironment,
) -> Option<bool> {
	let Key = WorkspaceTrustStorageKey(Environment)?;

	match Environment.GetStorageValue(true, &Key).await {
		Ok(Some(Value::Bool(Trusted))) => Some(Trusted),

		Ok(_) => None,

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [WorkspaceProvider] Failed to read persisted trust \
				 for '{}': {}",
				Key,
				Error
			);

			None
		},
	}
}

/// Persists an explicit trust decision for the current workspace. Storage
/// failures are logged and never fail the caller.
async fn PersistWorkspaceTrust(Environment:&MountainEnvironment, Trusted:bool) {
	let Some(Key) = WorkspaceTrustStorageKey(Environment) else {
		return;
	};

	match Environment
		.UpdateStorageValue(true, Key.clone(), Some(Value::Bool(Trusted)))
		.await
	{
		Ok(()) => {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] Persisted trust={} for '{}'",
				Trusted,
				Key
			);
		},

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [WorkspaceProvider] Failed to persist trust for '{}': {}",
				Key,
				Error
			);
		},
	}
}

#[async_trait]
impl Workspace::Provider::Trait for MountainEnvironment {
	/// Retrieves information about all currently open workspace folders.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Error_Common::Enum> {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] Getting workspace folders info."
		);

		let FoldersGuard =
			self.ApplicationState.Workspace.GetWorkSpaceFolders();

		Ok(FoldersGuard
			.iter()
			.map(|f| (f.URI.clone(), f.Name.clone(), f.Index))
			.collect())
	}

	/// Retrieves information for the specific workspace folder that contains a
	/// given URI.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceFolderInfo(
		&self,

		URIToMatch:Url,
	) -> Result<Option<(Url, String, usize)>, Error_Common::Enum> {
		let FoldersGuard =
			self.ApplicationState.Workspace.GetWorkSpaceFolders();

		for Folder in FoldersGuard.iter() {
			if URIStartsWithFolder(&URIToMatch, &Folder.URI) {
				return Ok(Some((
					Folder.URI.clone(),
					Folder.Name.clone(),
					Folder.Index,
				)));
			}
		}

		Ok(None)
	}

	/// Gets the name of the current workspace.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceName(
		&self,
	) -> Result<Option<String>, Error_Common::Enum> {
		self.ApplicationState.GetWorkSpaceIdentifier().map(Some)
	}

	/// Gets the path to the workspace configuration file (`.code-workspace`).
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn GetWorkSpaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Error_Common::Enum> {
		Ok(self.ApplicationState.Workspace.GetConfigurationPath().clone())
	}

	/// Checks if the current workspace is trusted.
	///
	/// Hydrates an explicit persisted decision from global storage (key
	/// `workspace.trust.<workspaceIdentifier>`) before answering, so a
	/// persisted denial overrides the default trust flag.
	///
	/// # Errors
	///
	/// Currently never returns `Err`.
	async fn IsWorkSpaceTrusted(&self) -> Result<bool, Error_Common::Enum> {
		let Current = self.ApplicationState.Workspace.GetTrustStatus();

		match LoadPersistedWorkspaceTrust(self).await {
			Some(Persisted) => {
				if Persisted != Current {
					self.ApplicationState.Workspace.SetTrustStatus(Persisted);
				}

				Ok(Persisted)
			},

			None => Ok(Current),
		}
	}

	/// Prompts the user to trust the current workspace.
	///
	/// Returns `Ok(true)` without prompting when the workspace is already
	/// trusted. Otherwise shows a message with the caller's `message` and
	/// `buttons` (VS Code `WorkspaceTrustRequestOptions` shape; each button
	/// keeps its `label` and optional `type`), stores the answer in
	/// `WorkspaceState`, persists it to global storage, emits
	/// `sky://workspace/trustChanged` and returns it. An explicit persisted
	/// decision is hydrated before the already-trusted check.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the prompt
	/// cannot be shown or times out.
	async fn RequestWorkSpaceTrust(
		&self,

		Options:Option<Value>,
	) -> Result<bool, Error_Common::Enum> {
		// An explicit persisted decision overrides the default trust flag
		// (for example the desktop app's boot-time `true`). Without one, keep
		// the in-memory value.
		if let Some(Persisted) = LoadPersistedWorkspaceTrust(self).await {
			if Persisted != self.ApplicationState.Workspace.GetTrustStatus() {
				self.ApplicationState.Workspace.SetTrustStatus(Persisted);
			}
		}

		if self.ApplicationState.Workspace.GetTrustStatus() {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] RequestWorkSpaceTrust: workspace already \
				 trusted"
			);

			return Ok(true);
		}

		use Common::UserInterface::{DTO::Severity, Provider::Trait as _};
		use tauri::Emitter;

		let Message = Options
			.as_ref()
			.and_then(|Each| Each.get("message"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.unwrap_or(
				"Do you trust the authors of the files in this workspace?",
			)
			.to_string();

		// VS Code `WorkspaceTrustRequestOptions.buttons`: `[{label, type}]`
		// where `type` is `Continue` (grant trust) or `Cancel`. Keep the
		// label as the action title (Sky resolves the clicked title) and the
		// type so the answer maps back to a boolean.
		let mut Actions:Vec<Value> = Vec::new();

		if let Some(Buttons) = Options
			.as_ref()
			.and_then(|Each| Each.get("buttons"))
			.and_then(Value::as_array)
		{
			for Button in Buttons {
				let Label = Button
					.get("label")
					.and_then(Value::as_str)
					.or_else(|| Button.as_str());

				let Some(Label) = Label else {
					continue;
				};

				let mut Action = serde_json::Map::new();

				Action.insert(
					"title".to_string(),
					Value::String(Label.to_string()),
				);

				if let Some(Kind) = Button.get("type") {
					Action.insert("type".to_string(), Kind.clone());
				}

				Actions.push(Value::Object(Action));
			}
		}

		if Actions.is_empty() {
			Actions = vec![
				serde_json::json!({ "title": "Trust Workspace", "type": "Continue" }),
				serde_json::json!({ "title": "Don't Trust", "type": "Cancel" }),
			];
		}

		let Selected = self
			.ShowMessage(
				Severity::Enum::Info,
				Message,
				Some(serde_json::json!({
					"actions": Actions.clone(),
					"modal": true,
				})),
			)
			.await?;

		// The first button (or a `Continue`-typed button) grants trust; a
		// dismissed prompt or a `Cancel` button denies it.
		let Trusted = match Selected {
			Some(Title) => {
				match Actions.iter().find(|Action| {
					Action.get("title").and_then(Value::as_str)
						== Some(Title.as_str())
				}) {
					Some(Action) => {
						Action
							.get("type")
							.and_then(Value::as_str)
							.map(|Kind| !Kind.eq_ignore_ascii_case("Cancel"))
							.unwrap_or(true)
					},

					None => false,
				}
			},

			None => false,
		};

		self.ApplicationState.Workspace.SetTrustStatus(Trusted);

		PersistWorkspaceTrust(self, Trusted).await;

		let _ = self.ApplicationHandle.emit(
			"sky://workspace/trustChanged",
			serde_json::json!({ "trusted": Trusted }),
		);

		dev_log!(
			"workspaces",
			"[WorkspaceProvider] RequestWorkSpaceTrust: user answered \
			 trusted={}",
			Trusted
		);

		Ok(Trusted)
	}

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
	async fn FindFilesInWorkSpace(
		&self,

		IncludePatternDTO:Value,

		ExcludePatternDTO:Option<Value>,

		MaxResults:Option<usize>,

		UseIgnoreFiles:bool,

		FollowSymlinks:bool,
	) -> Result<Vec<Url>, Error_Common::Enum> {
		dev_log!(
			"workspaces",
			"[WorkspaceProvider] FindFilesInWorkSpace called"
		);

		let IncludePattern = match ExtractGlobPattern(&IncludePatternDTO) {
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
			.and_then(ExtractGlobPattern)
			.filter(|P| !P.is_empty());

		let Cap = MaxResults.unwrap_or(10_000).max(1);

		let IncludeMatcher = GlobBuilder::new(&IncludePattern)
			.literal_separator(false)
			.build()
			.map(|G| G.compile_matcher())
			.map_err(|Error| {
				Error_Common::Enum::InvalidArgument {
					ArgumentName:"IncludePattern".into(),
					Reason:Error.to_string(),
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
							Error_Common::Enum::InvalidArgument {
								ArgumentName:"ExcludePattern".into(),
								Reason:Error.to_string(),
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
		let RestrictBase = ExtractRelativeBase(&IncludePatternDTO);

		let Folders:Vec<PathBuf> = self
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders()
			.iter()
			.filter_map(|Folder| Folder.URI.to_file_path().ok())
			.collect();

		if Folders.is_empty() {
			dev_log!(
				"workspaces",
				"[FindFilesInWorkSpace] no workspace folders → []"
			);

			return Ok(Vec::new());
		}

		let WalkRoots:Vec<PathBuf> = match &RestrictBase {
			Some(Base) => {
				let BasePath = PathBuf::from(Base);

				if Folders.iter().any(|F| {
					BasePath.starts_with(F) || F.starts_with(&BasePath)
				}) {
					vec![BasePath]
				} else {
					Folders.clone()
				}
			},

			None => Folders.clone(),
		};

		// Cache lookup: return a clone of the stored result when the same
		// (folders, include, exclude, cap, flags) tuple was walked within
		// the TTL window. The workbench fires findFiles repeatedly during
		// Cmd+P typing - serving the second-and-later calls from cache
		// drops the per-keystroke latency from "walk the tree" to a
		// HashMap lookup.
		let CacheKey = FindFilesCacheKey {
			Cap,

			Exclude:ExcludePattern.clone(),

			Folders:WalkRoots.clone(),

			FollowSymlinks,

			Include:IncludePattern.clone(),

			RestrictBase:RestrictBase.clone(),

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

		let LeaderNotify:Arc<Notify> = match {
			let Eliminated:SingleFlightRole = {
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
			Key:FindFilesCacheKey,

			Notify:Arc<Notify>,

			Completed:bool,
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
			Completed:false,

			Key:CacheKey.clone(),

			Notify:LeaderNotify,
		};

		let Results:Arc<Mutex<Vec<Url>>> =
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
						.unwrap_or_else(|e| e.into_inner())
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
						Ok(R) => R.to_string_lossy().replace('\\', "/"),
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

		let Final = Arc::try_unwrap(Results)
			.map_err(|_| {
				Error_Common::Enum::Unknown {
					Description:"FindFilesInWorkSpace: result Arc had \
					             outstanding refs"
						.into(),
				}
			})?
			.into_inner()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		// The ignore walker is parallel, so its push order is scheduling order;
		// sort the final URI list so callers and the cache see a deterministic
		// result.
		let mut Final = Final;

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

	/// Opens a file in the editor by emitting the same
	/// `sky://editor/openDocument` event the workbench's
	/// `IEditorService.openEditor(uri)` path produces. Sky's bridge
	/// listens on this event and forwards through to the live
	/// `__CEL_SERVICES__.Commands.executeCommand("vscode.open", ...)`
	/// inside the Output workbench bundle, which is what actually
	/// surfaces the file in the editor area.
	///
	/// Path resolution: accepts an absolute path (already a `PathBuf`).
	/// Constructs a `file://` URI via `Url::from_file_path` for
	/// proper percent-encoding of unicode / special chars; falls
	/// back to a manual prefix for relative paths (rare; Mountain
	/// callers always pass absolute paths via the trait).
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::UserInterfaceInteraction` when the emit
	/// fails.
	async fn OpenFile(&self, path:PathBuf) -> Result<(), Error_Common::Enum> {
		use tauri::Emitter;

		dev_log!(
			"workspaces",
			"[WorkspaceProvider] OpenFile called for: {:?}",
			path
		);

		self.ApplicationHandle
			.emit(
				"sky://editor/openDocument",
				serde_json::json!({
							"uri": (match Url::from_file_path(&path) {
					Ok(U) => U.to_string(),

					Err(_) => format!("file://{}", path.to_string_lossy()),
				}),
							"viewColumn": null,
						}),
			)
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})?;

		Ok(())
	}

	/// Returns the workspace configuration file as a `file://` URL, if any.
	async fn GetWorkSpaceFile(
		&self,
	) -> Result<Option<Url>, Error_Common::Enum> {
		Ok(self
			.ApplicationState
			.Workspace
			.GetConfigurationPath()
			.and_then(|Path| Url::from_file_path(Path).ok()))
	}

	/// Returns the single workspace folder's native path, if there is exactly
	/// one folder.
	async fn GetRootPath(
		&self,
	) -> Result<Option<String>, Error_Common::Enum> {
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		match Folders.as_slice() {
			[Single] => Ok(Single
				.URI
				.to_file_path()
				.ok()
				.map(|Path| Path.to_string_lossy().into_owned())),

			_ => Ok(None),
		}
	}

	/// Returns the open documents from the document mirror as JSON values.
	async fn GetTextDocuments(
		&self,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let Documents = self.ApplicationState.Feature.Documents.GetAll();

		Ok(Documents
			.into_values()
			.map(|Document| {
				serde_json::to_value(Document).unwrap_or(Value::Null)
			})
			.collect())
	}

	/// Returns the workspace folder containing `URI` as `{ uri, name, index }`.
	async fn GetWorkSpaceFolder(
		&self,

		URI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let Info = self.GetWorkSpaceFolderInfo(URI).await?;

		Ok(Info.map(|(FolderURI, Name, Index)| {
			json!({
				"index": Index,
				"name": Name,
				"uri": FolderURI.to_string(),
			})
		}))
	}

	/// Returns `URI` relative to its workspace folder, optionally prefixed
	/// with the folder name.
	async fn AsRelativePath(
		&self,

		URI:Url,

		IncludeWorkspaceFolder:bool,
	) -> Result<String, Error_Common::Enum> {
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		let Info = self.GetWorkSpaceFolderInfo(URI.clone()).await?;

		let Relative = match (&Info, URI.to_file_path()) {
			(Some((FolderURI, _, _)), Ok(FilePath)) => {
				match FolderURI.to_file_path() {
					Ok(FolderPath) => {
						match FilePath.strip_prefix(&FolderPath) {
							Ok(Rel) => {
								Rel.to_string_lossy().replace('\\', "/")
							},

							Err(_) => FilePath
								.to_string_lossy()
								.replace('\\', "/"),
						}
					},

					Err(_) => FilePath.to_string_lossy().replace('\\', "/"),
				}
			},

			_ => URI.path().trim_start_matches('/').to_string(),
		};

		match (IncludeWorkspaceFolder || Folders.len() > 1, &Info) {
			(true, Some((_, Name, _))) if !Name.is_empty() => {
				Ok(format!("{}/{}", Name, Relative))
			},

			_ => Ok(Relative),
		}
	}

	/// Reports whether `URI` is trusted. Trust is workspace-level, so this
	/// answers from the workspace trust state.
	async fn IsResourceTrusted(
		&self,

		URI:Url,
	) -> Result<bool, Error_Common::Enum> {
		let _ = URI;

		self.IsWorkSpaceTrusted().await
	}

	/// Searches file contents across the workspace by delegating to
	/// `Search::Trait::TextSearch`.
	async fn FindTextInFiles(
		&self,

		Query:Value,

		Options:Value,
	) -> Result<Value, Error_Common::Enum> {
		use Common::Search::Trait as _;

		self.TextSearch(Query, Options).await
	}

	/// Registers a recursive file-system watcher for the glob's base (or the
	/// first workspace folder) and returns its numeric handle.
	async fn CreateFileSystemWatcher(
		&self,

		GlobPattern:Value,

		IgnoreCreate:bool,

		IgnoreChange:bool,

		IgnoreDelete:bool,
	) -> Result<u32, Error_Common::Enum> {
		let _ = (IgnoreCreate, IgnoreChange, IgnoreDelete);

		let Pattern = ExtractGlobPattern(&GlobPattern);

		let Root = match ExtractRelativeBase(&GlobPattern) {
			Some(Base) => PathBuf::from(Base),

			None => self
				.ApplicationState
				.Workspace
				.GetWorkSpaceFolders()
				.first()
				.and_then(|Folder| Folder.URI.to_file_path().ok())
				.ok_or_else(|| Error_Common::Enum::InvalidArgument {
					ArgumentName:"GlobPattern".into(),
					Reason:"CreateFileSystemWatcher requires a workspace \
					         folder or a RelativePattern base"
						.into(),
				})?,
		};

		let ID = self.ApplicationState.GetNextProviderHandle();

		self.RegisterWatcher(
			format!("workspace-watcher:{}", ID),
			Root,
			true,
			Pattern,
		)
		.await?;

		Ok(ID)
	}

	/// Registers a file-system provider for `Scheme` by delegating to the
	/// `FileSystem::Provider::Trait` implementation, which records the
	/// scheme → handle/capabilities entry in
	/// `Environment::FileSystemProvider::Registry`.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		Common::FileSystem::Provider::Trait::RegisterFileSystemProvider(
			self,
			Scheme,
			ProviderHandle,
			SideCarIdentifier,
			Options,
		)
		.await
	}

	/// Replaces the `[Start, Start + DeleteCount)` folder range with `Added`
	/// and notifies the workspace delta.
	async fn UpdateWorkspaceFolders(
		&self,

		Start:u32,

		DeleteCount:u32,

		Added:Vec<Value>,
	) -> Result<bool, Error_Common::Enum> {
		let Workspace = &self.ApplicationState.Workspace;

		let mut Folders = Workspace.GetWorkSpaceFolders();

		let StartIndex = (Start as usize).min(Folders.len());

		let EndIndex =
			StartIndex.saturating_add(DeleteCount as usize).min(Folders.len());

		let mut ParsedAdded:Vec<WorkSpaceFolderStateDTO> = Vec::new();

		for Entry in &Added {
			let URIValue =
				Entry.get("uri").cloned().unwrap_or_else(|| Entry.clone());

			let URIString = match &URIValue {
				Value::String(Text) => Text.clone(),

				Value::Object(Object) => Object
					.get("value")
					.or_else(|| Object.get("external"))
					.or_else(|| Object.get("path"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				_ => String::new(),
			};

			if URIString.is_empty() {
				continue;
			}

			let Ok(URI) = Url::parse(&URIString) else {
				continue;
			};

			let Name = Entry
				.get("name")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| {
					URI.path()
						.trim_end_matches('/')
						.rsplit('/')
						.next()
						.unwrap_or("")
						.to_string()
				});

			if let Ok(Folder) = WorkSpaceFolderStateDTO::New(URI, Name, 0) {
				ParsedAdded.push(Folder);
			}
		}

		let Changed = DeleteCount > 0 || !ParsedAdded.is_empty();

		Folders.splice(StartIndex..EndIndex, ParsedAdded);

		for (Index, Folder) in Folders.iter_mut().enumerate() {
			Folder.Index = Index;
		}

		if Changed {
			crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify(
				Workspace, Folders,
			);
		}

		Ok(Changed)
	}
}

#[async_trait]
impl Workspace::EditApplier::Trait for MountainEnvironment {
	/// Applies a workspace edit. Two-tier behaviour:
	///
	///   1. Emit `sky://editor/applyEdits` per URI so the workbench's
	///      `BulkEditService` applies edits to documents currently open in the
	///      editor (the canonical path - keeps undo / dirty state intact).
	///   2. For URIs that aren't currently tracked by the document mirror, fall
	///      through to a direct on-disk apply: read the file, sort edits by
	///      descending offset, splice each edit's `newText` into place, write
	///      atomically. Lets refactoring extensions touch files the user hasn't
	///      opened.
	///
	/// Each `TextEdit` is a JSON shape matching VS Code's
	/// `TextEditDTO`: `{ range: { start: {line, character}, end:
	/// {line, character} }, newText: string }`. Line/character are
	/// zero-based.
	///
	/// # Errors
	///
	/// Currently never returns `Err`; per-URI disk failures are reported
	/// through `Ok(false)`.
	async fn ApplyWorkSpaceEdit(
		&self,

		Edit:Struct,
	) -> Result<bool, Error_Common::Enum> {
		use tauri::Emitter;

		dev_log!(
			"workspaces",
			"[WorkSpaceEditApplier] Applying workspace edit"
		);

		let Struct { Edits } = Edit;

		let DocumentMirror = &self.ApplicationState.Feature.Documents;

		let mut AnyFailure = false;

		for (DocumentURIValue, TextEdits) in Edits {
			let URIString = M!(DocumentURIValue
				|> Str
				|> Map(String::from)
				|> Or_Else(|| M!(DocumentURIValue
					|> Key("value")
					|> Texted
					|> Map(String::from)))
				|> Default);

			if URIString.is_empty() {
				dev_log!(
					"workspaces",
					"warn: [WorkSpaceEditApplier] empty URI in edit; skipping"
				);

				continue;
			}

			// Tier 1: workbench-open document → emit Sky event.
			let _ = self.ApplicationHandle.emit(
				"sky://editor/applyEdits",
				serde_json::json!({
					"edits": TextEdits,
					"uri": URIString,
				}),
			);

			// Tier 2: if the document mirror doesn't know this URI,
			// also splice the edits to disk so refactors that touch
			// closed files actually mutate them. The renderer's
			// edit-apply path is a no-op on URIs it doesn't host -
			// the dual emit is safe (event lands in renderer for the
			// same-document case; on-disk writes happen for closed
			// files only).

			if !DocumentMirror.Get(&URIString).is_some() {
				match ApplyEditsToDisk(&URIString, &TextEdits).await {
					Err(Error) => {
						AnyFailure = true;

						dev_log!(
							"workspaces",
							"warn: [WorkSpaceEditApplier] on-disk apply \
							 failed for {}: {}",
							URIString,
							Error
						);
					},

					Ok(_) => {},
				}
			}
		}

		Ok(!AnyFailure)
	}
}

/// Splice a list of `TextEditDTO`-shaped edits into the file at
/// `URIString`. Edits are applied in **descending** start offset so
/// each subsequent edit's offsets stay valid. Errors propagate as
/// `Error::Common::Enum::FromStandardIOError` for read/write failures and
/// `Error::Common::Enum::InvalidArgument` for an unsupported URI scheme.
async fn ApplyEditsToDisk(
	URIString:&str,

	TextEdits:&[Value],
) -> Result<(), Error_Common::Enum> {
	use std::path::Path;

	// A `file://` URI must be decoded through `Url::to_file_path` so percent
	// escapes and the Windows `/C:/...` drive form become a native path; a
	// bare absolute path is accepted as-is.
	let RawPath:PathBuf = if URIString.starts_with("file://") {
		crate::IPC::URIComponents::FromFilePath::ToPath(URIString)
	} else if URIString.starts_with('/')
		|| (cfg!(windows) && Path::new(URIString).is_absolute())
	{
		PathBuf::from(URIString)
	} else {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"uri".into(),
			Reason:format!(
				"ApplyWorkSpaceEdit: unsupported scheme in {}",
				URIString
			),
		});
	};

	let Path = RawPath.as_path();

	let Original = tokio::fs::read_to_string(Path).await.map_err(|Error| {
		Error_Common::Enum::FromStandardIOError(
			Error,
			Path.to_path_buf(),
			"ApplyWorkSpaceEdit.Read",
		)
	})?;

	// Convert (line, character) positions to absolute byte offsets via
	// a single line-prefix scan. Edits referencing positions past EOF
	// are clamped to EOF (matches VS Code's bulk-edit forgiving
	// semantics on truncated files).
	let LineOffsets = ComputeLineOffsets(&Original);

	let mut WithOffsets:Vec<(usize, usize, String)> =
		Vec::with_capacity(TextEdits.len());

	for Edit in TextEdits {
		let StartLine = Edit
			.pointer("/range/start/line")
			.and_then(Value::as_u64)
			.unwrap_or(0) as usize;

		let StartChar = Edit
			.pointer("/range/start/character")
			.and_then(Value::as_u64)
			.unwrap_or(0) as usize;

		let EndLine = Edit
			.pointer("/range/end/line")
			.and_then(Value::as_u64)
			.unwrap_or(StartLine as u64) as usize;

		let EndChar = Edit
			.pointer("/range/end/character")
			.and_then(Value::as_u64)
			.unwrap_or(StartChar as u64) as usize;

		let NewText = M!(Edit |> Key("newText") |> Texted |> Or("") |> Genic);

		WithOffsets.push((
			LinePosToOffset(&LineOffsets, &Original, StartLine, StartChar),
			LinePosToOffset(&LineOffsets, &Original, EndLine, EndChar),
			NewText,
		));
	}

	WithOffsets.sort_by(|A, B| B.0.cmp(&A.0));

	let mut Mutated = Original;

	for (Start, End, NewText) in WithOffsets {
		let SafeStart = Start.min(Mutated.len());

		let SafeEnd = End.max(SafeStart).min(Mutated.len());

		Mutated.replace_range(SafeStart..SafeEnd, &NewText);
	}

	// Write via tempfile + rename for atomicity. Avoids torn writes
	// if the process is killed mid-mutation.
	let TempPath = Path.with_extension(format!(
		"{}.land-tmp-{}",
		Path.extension().and_then(|E| E.to_str()).unwrap_or("tmp"),
		std::process::id()
	));

	tokio::fs::write(&TempPath, Mutated.as_bytes()).await.map_err(|Error| {
		Error_Common::Enum::FromStandardIOError(
			Error,
			TempPath.clone(),
			"ApplyWorkSpaceEdit.Write",
		)
	})?;

	tokio::fs::rename(&TempPath, Path).await.map_err(|Error| {
		Error_Common::Enum::FromStandardIOError(
			Error,
			Path.to_path_buf(),
			"ApplyWorkSpaceEdit.Rename",
		)
	})?;

	Ok(())
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn FindFiles_Cache_Accepts_Heap_Keys() {
		let Key = FindFilesCacheKey {
			Cap:10,

			Exclude:None,

			Folders:vec![PathBuf::from("/tmp/land-find-files-cache-test")],

			FollowSymlinks:false,

			Include:"**/*.rs".to_string(),

			RestrictBase:None,

			UseIgnoreFiles:false,
		};

		FindFilesCachePut(
			Key.clone(),
			vec![Url::parse("file:///tmp/land-a.rs").expect("url")],
		);

		assert_eq!(
			FindFilesCacheGet(&Key).map(|Results| Results.len()),
			Some(1),
			"heap-keyed find-files cache must store and read"
		);

		{
			let mut Guard = FindFilesInFlight().lock().expect("inflight lock");

			let _ = Guard.insert(Key.clone(), Arc::new(Notify::new()));

			assert!(Guard.contains_key(&Key));

			let _ = Guard.remove(&Key);
		}

		ClearFindFilesCache();

		assert!(FindFilesCacheGet(&Key).is_none());
	}
}
