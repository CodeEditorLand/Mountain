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
//!   the answer through `WorkspaceState::SetTrustStatus`, persists it to global
//!   memento storage, emits `sky://workspace/trustChanged` and returns it. A
//!   dismissed prompt is `false`; a prompt failure propagates as
//!   `UserInterfaceInteraction`.
//! - On a trust transition `RequestWorkSpaceTrust` also sends the Cocoon
//!   notifications `$onDidGrantWorkspaceTrust` (only for false -> true) and
//!   `$onDidChangeWorkspaceTrustedFolders` (every transition), so
//!   `workspace.onDidGrantWorkspaceTrust` and
//!   `workspace.onDidChangeWorkspaceTrustedFolders` reach extensions;
//!   `IsWorkSpaceTrusted` sends the same pair when hydrating a persisted
//!   decision changes the in-memory flag.
//! - The extended `workspace` surface is backed where state exists:
//!   `GetWorkSpaceFile` and `GetRootPath` derive from the folder/config state,
//!   `GetTextDocuments` serialises the open-document mirror,
//!   `GetWorkSpaceFolder`/`AsRelativePath` use folder-boundary matching,
//!   `IsResourceTrusted` answers from workspace trust, `FindTextInFiles`
//!   delegates to `Search::Trait::TextSearch`, `CreateFileSystemWatcher`
//!   registers through `RegisterFilteredWatcher` with the caller's per-kind
//!   ignore flags, and `UpdateWorkspaceFolders` replaces a folder range through
//!   `WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify`.
//! - `RegisterFileSystemProvider` delegates to
//!   `FileSystem::Provider::Trait::RegisterFileSystemProvider`, which records
//!   the scheme → handle/capabilities entry in
//!   `Environment::FileSystemProvider::Registry`; the workspace trait has no
//!   unregister counterpart (`UnregisterFileSystemProvider` lives on
//!   `FileSystem::Provider::Trait`).
//! - The remaining provider-registration surface records real state:
//!   `RegisterTextDocumentContentProvider` and
//!   `RegisterRemoteAuthorityResolver` delegate to
//!   `LanguageFeature::Registry::Trait::RegisterProvider`;
//!   `RegisterTaskProvider` stores the handle/type in `Feature.Tasks`;
//!   `RegisterNotebookSerializer` stores the serializer in
//!   `MainThread.Notebooks.Serializers`; the search, tunnel, canonical-URI,
//!   edit-session-identity, port-attributes, timeline, workspace-timeline and
//!   AI-text-search providers are stored in their `MainThread.Services`
//!   registries; `OpenTunnel` mints a tunnel id from `NextTunnelID` and
//!   `GetTunnels` returns the stored descriptors.
//! - Canonical-URI and edit-session-identity providers are real reverse
//!   callers: `ProvideCanonicalUri(URI, TargetScheme)` sends
//!   `ExtHostWorkspace$provideCanonicalUri` for the provider registered under
//!   the URI scheme and is invoked by `IsResourceTrusted` for non-`file`
//!   schemes (workspace-trust canonicalization);
//!   `GetEditSessionIdentifier(Folder)`, `MatchEditSessionIdentity(Folder,
//!   Identity1, Identity2)` and `WillCreateEditSessionIdentity(Folder,
//!   Timeout)` send `ExtHostWorkspace$getEditSessionIdentifier`,
//!   `ExtHostWorkspace$provideEditSessionIdentityMatch` and
//!   `ExtHostWorkspace$onWillCreateEditSessionIdentity`; the last three plus
//!   `AnnounceWorkspaceFolderIdentity` run when workspace folders are added
//!   (Track `$updateWorkspaceFolders`, `UpdateWorkspaceFolders` and Cocoon's
//!   `update_work_space_folders`). Each provider registry entry carries a
//!   `state` transition (`registered` -> `requested` -> `replied`/`matched` or
//!   `failed`) and the last request/reply fields.
//!   `UnregisterCanonicalUriProvider` and
//!   `UnregisterEditSessionIdentityProvider` remove the entry whose `handle`
//!   matches the unregistered provider.
//! - The typed and proposed workspace surface is backed by state:
//!   `GetWorkSpaceFolders`/`ResolveWorkSpaceFolder` return typed
//!   `DTO::WorkspaceFolder` values; `GetTextDiff` computes a line-level LCS
//!   diff over the open-document mirror or the on-disk file; `Decode`/`Encode`
//!   support utf8, utf16le and latin1; `FindFiles2` fans out over
//!   `FindFilesInWorkSpace`; `ApplyEditSequence` applies each step through
//!   `ApplyWorkSpaceEdit`; `GetRemoteExecServer` answers `None` for a local
//!   authority and an unavailable descriptor otherwise;
//!   `InvokeFileSearchProvider`/`InvokeTextSearchProvider` run the local
//!   workspace walk/search for the `file` scheme and, for a registered
//!   non-`file` scheme, forward to the owning extension host over the
//!   `search.provideFileSearchResults`/`search.provideTextSearchResults`
//!   reverse routes with `{ handle, session, query }` and collect the streamed
//!   `$handleFileMatch`/`$handleTextMatch` batches into the returned
//!   `Vec<Url>`/`Value`; an unregistered scheme returns `FeatureNotAvailable`
//!   and a transport failure returns `IPCError`; every
//!   `OnWill*`/`OnDid*`/`OnDidChangeTunnels` subscription records its
//!   `ListenerHandle` through `SubscriptionProvider`.
//! - `RunWillFileOperation(Operation, Files)`: runs the
//!   `workspace.onWill*Files` participants before a real file operation. It
//!   sends `$onWillRunFileOperation` to `cocoon-main` with the real
//!   `FileOperation` (0 create, 1 delete, 2 move, 3 copy), the file entries (`{
//!   uri }` for create/delete/copy, `{ oldUri, newUri }` for move) and
//!   `files.participants.timeout` (default 5 s), applies the returned text
//!   edits through `ApplyWorkSpaceEdit`, and returns the participant extension
//!   names. The operation then runs and the existing `$acceptDid*Files`
//!   notifications stay unchanged.
//!
//! ## Limits
//!
//! - Trust persistence covers the workspace as a whole (not individual
//!   resources): the decision is stored under a workspace-identifier key in
//!   global memento storage and is written through the debounced storage path.
//!   No workspace (`NO_WORKSPACE`) stores no decision.
//! - Hydration happens when a workspace-trust provider method runs, not eagerly
//!   at boot; before the first call, readers of
//!   `WorkspaceState::GetTrustStatus` see the default flag.
//! - `GetWorkSpaceFolderInfo` matches by URI path boundary (a trailing `/`
//!   after the folder URI, case-insensitive on Windows), not by resolving `..`
//!   segments or comparing filesystem canonical paths.
//! - `FindFilesInWorkSpace` deduplicates results by URI string after sorting,
//!   so overlapping walk roots yield one entry per file.
//! - `ApplyWorkSpaceEdit` reports per-URI disk failures through `Ok(false)`
//!   rather than an `Err`.
//! - `IsResourceTrusted` is workspace-level, not per-resource.
//! - Non-`file` search-provider invocation is reverse-bridged per registered
//!   scheme: a missing registration returns `FeatureNotAvailable` and a
//!   transport error returns `IPCError` (no `ProviderInvocation` stub). The
//!   extension host's streamed batches are matched by `(handle, session)` and
//!   the session is drained for a short quiet period after the `$provide*`
//!   request settles (bounded by a hard maximum) before it is removed; the
//!   workspace trait has no cancel or `clearCache` call.
//! - `GetRemoteExecServer` never reports an available exec server; the local
//!   host has none and remote authorities answer `Available: false`.
//! - `GetTextDiff` computes line-level changes only (no inner character changes
//!   or moves) and falls back to one coarse change block with `MayBeIncomplete`
//!   when either changed remainder exceeds 2000 lines.
//! - `CreateFileSystemWatcher` always registers a recursive watcher; its
//!   numeric handle is allocated from the provider-handle counter and the
//!   per-kind ignore flags are carried in the `WatchFilter`.
//! - The `OnWill*`/`OnDid*`/`OnDidChangeTunnels` overrides record listener
//!   handles in the reserved `SubscriptionProvider` registry, which is
//!   bookkeeping only; real will-event delivery is the out-of-band
//!   `RunWillFileOperation` call made by the native file handlers, and did
//!   events stay on the existing `$acceptDid*Files` notifications.
//! - `RunWillFileOperation` applies text-edit participants only: file-operation
//!   edits (`oldResource`/`newResource`) in a participant `WorkspaceEdit` are
//!   dropped, and a participant edit failure is logged without blocking the
//!   real file operation.
//! - The will request is not cancellable: it carries no per-request
//!   cancellation token, fails open at `timeout + 5 s`, and returns an empty
//!   participant list immediately when `cocoon-main` is not connected.
//! - `ProvideCanonicalUri` returns `None` when no provider is registered for
//!   the URI scheme or the reverse request fails; `IsResourceTrusted` then
//!   keeps the original URI (trust itself stays workspace-level, so the
//!   canonical URI does not change the answer). Edit-session identity requests
//!   are best-effort: a missing provider, transport failure or empty identity
//!   yields no identity, and `AnnounceWorkspaceFolderIdentity` only compares
//!   identities already recorded for other folders of the same scheme (no
//!   incoming edit-session payload exists in Land yet).

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;

use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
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

use super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::{
		ComputeLineOffsets,
		LinePosToOffset,
	},
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::{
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

/// Per-invocation timeout for one reverse-bridged search provider request.
const SearchInvocationTimeoutMilliseconds:u64 = 30_000;

/// Monotonic session identifier for one reverse-bridged search-provider
/// invocation.
static NextSearchSession:AtomicU64 = AtomicU64::new(1);

/// One in-flight non-file search-provider invocation whose streamed batches
/// are collected from Mountain's `handleFileMatch`/`handleTextMatch` relay
/// effects.
struct SearchInvocation {
	/// Provider handle the extension host registered for the scheme.
	Handle:u64,

	/// Raw batches delivered by `$handleFileMatch` or `$handleTextMatch`.
	Batches:Vec<Value>,

	/// Instant the most recent batch was recorded (for the settle grace).
	LastBatchAt:Instant,
}

/// Returns the process-wide table of active search invocations keyed by the
/// numeric session identifier passed to the ext host's `$provide*` method.
fn SearchInvocations() -> &'static Mutex<HashMap<String, SearchInvocation>> {
	static Invocations:OnceLock<Mutex<HashMap<String, SearchInvocation>>> =
		OnceLock::new();

	Invocations.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Registers a fresh session for a reverse-bridged search invocation and
/// returns its numeric session id.
fn OpenSearchInvocation(Handle:u64) -> u64 {
	let Session = NextSearchSession.fetch_add(1, AtomicOrdering::Relaxed);

	if let Ok(mut Invocations) = SearchInvocations().lock() {
		Invocations.insert(
			Session.to_string(),
			SearchInvocation {
				Batches:Vec::new(),
				Handle,
				LastBatchAt:Instant::now(),
			},
		);
	}

	Session
}

/// Removes a search session and returns the streamed batches it collected.
fn CloseSearchInvocation(Session:u64) -> Vec<Value> {
	SearchInvocations()
		.lock()
		.ok()
		.and_then(|mut Invocations| Invocations.remove(&Session.to_string()))
		.map(|Invocation| Invocation.Batches)
		.unwrap_or_default()
}

/// Removes an abandoned search session when its invocation future is dropped
/// before `SettleSearchInvocation` runs.
struct SearchSessionGuard(u64);

impl Drop for SearchSessionGuard {
	fn drop(&mut self) { let _ = CloseSearchInvocation(self.0); }
}

/// Waits for the relayed `$handleFileMatch`/`$handleTextMatch` batches that
/// were issued before the `$provide*` reply to reach Mountain, then closes the
/// session and returns everything it collected.
///
/// The extension host fires each batch callback without awaiting it, so a
/// batch can arrive after the `$provide*` reverse request resolves; this
/// settles once no batch has arrived for a short quiet period (bounded by a
/// hard maximum wait).
async fn SettleSearchInvocation(Session:u64) -> Vec<Value> {
	const QuietPeriod:Duration = Duration::from_millis(25);

	const MaximumWait:Duration = Duration::from_millis(500);

	let Started = Instant::now();

	loop {
		let Idle = {
			let Ok(Invocations) = SearchInvocations().lock() else {
				break;
			};

			match Invocations.get(&Session.to_string()) {
				Some(Invocation) => Invocation.LastBatchAt.elapsed(),

				None => QuietPeriod,
			}
		};

		if Idle >= QuietPeriod || Started.elapsed() >= MaximumWait {
			break;
		}

		tokio::time::sleep(Duration::from_millis(5)).await;
	}

	CloseSearchInvocation(Session)
}

/// Records one streamed `$handleFileMatch`/`$handleTextMatch` batch for the
/// active invocation identified by the positional `[handle, session, data]`
/// parameters Mountain's Track effect receives from Cocoon's Relay.
///
/// Batches for a session that is not active (or whose handle differs) are
/// ignored so a late callback cannot grow a finished invocation.
pub fn RecordSearchBatch(Parameters:&Value) {
	let Some(Session) = Parameters.get(1) else {
		return;
	};

	let SessionKey = match Session {
		Value::Number(Number) => Number.to_string(),

		Value::String(Text) => Text.clone(),

		_ => return,
	};

	let Handle = Parameters.get(0).and_then(Value::as_u64);

	let Data = Parameters.get(2).cloned().unwrap_or(Value::Null);

	if let Ok(mut Invocations) = SearchInvocations().lock() {
		if let Some(Invocation) = Invocations.get_mut(&SessionKey) {
			if Handle.map(|Value_| Value_ == Invocation.Handle).unwrap_or(true)
			{
				Invocation.Batches.push(Data);

				Invocation.LastBatchAt = Instant::now();
			}
		}
	}
}

/// Serialises one folder URI as VS Code's `UriComponents` with the `$mid: 1`
/// marker so `ExtHostSearch.reviveQuery` revives it into a real `URI`.
fn SearchFolderComponents(Folder:&Url) -> Value {
	json!({
		"$mid": 1,
		"authority": Folder.authority(),
		"fragment": Folder.fragment().unwrap_or(""),
		"path": Folder.path(),
		"query": Folder.query().unwrap_or(""),
		"scheme": Folder.scheme(),
	})
}

/// Builds VS Code's glob-map expression (`{ "<glob>": true }`) from a pattern
/// list.
fn SearchGlobMap(Patterns:&[String]) -> Value {
	let mut Map = serde_json::Map::new();

	for Pattern in Patterns {
		if !Pattern.is_empty() {
			Map.insert(Pattern.clone(), Value::Bool(true));
		}
	}

	Value::Object(Map)
}

/// Builds the `folderQueries` array the ext host's file/text search managers
/// expect from the shared `SearchOptions` and optional per-folder encoding.
fn SearchFolderQueries(
	Environment:&MountainEnvironment,

	Options:&Common::Workspace::DTO::SearchOptions,

	Encoding:Option<&str>,
) -> Vec<Value> {
	let Folders:Vec<Url> = match Options.Folder.trim() {
		"" => {
			Environment
				.ApplicationState
				.Workspace
				.GetWorkSpaceFolders()
				.into_iter()
				.map(|Folder| Folder.URI)
				.collect()
		},

		Text => {
			match Url::parse(Text) {
				Ok(Folder) => vec![Folder],

				Err(_) => Vec::new(),
			}
		},
	};

	let Includes = SearchGlobMap(&Options.Includes);

	let Excludes = SearchGlobMap(&Options.Excludes);

	Folders
		.into_iter()
		.map(|Folder| {
			let mut Query = json!({
				"disregardGlobalIgnoreFiles": !Options.UseGlobalIgnoreFiles,
				"disregardIgnoreFiles": !Options.UseIgnoreFiles,
				"disregardParentIgnoreFiles": !Options.UseParentIgnoreFiles,
				"folder": SearchFolderComponents(&Folder),
				"ignoreSymlinks": !Options.FollowSymlinks,
			});

			if let Some(Object) = Query.as_object_mut() {
				if !Includes
					.as_object()
					.map(|Map| Map.is_empty())
					.unwrap_or(true)
				{
					Object
						.insert("includePattern".to_string(), Includes.clone());
				}

				if !Excludes
					.as_object()
					.map(|Map| Map.is_empty())
					.unwrap_or(true)
				{
					Object.insert(
						"excludePattern".to_string(),
						json!([{ "pattern": Excludes }]),
					);
				}

				if let Some(Encoding) = Encoding.filter(|Text| !Text.is_empty())
				{
					Object.insert("fileEncoding".to_string(), json!(Encoding));
				}
			}

			Query
		})
		.collect()
}

/// Reads the ext-host cache key from the opaque `Session` option (a bare
/// string or an object with `cacheKey`).
fn SearchCacheKey(Session:&Option<Value>) -> Option<String> {
	match Session {
		Some(Value::String(Text)) if !Text.is_empty() => Some(Text.clone()),

		Some(Value::Object(Object)) => {
			Object
				.get("cacheKey")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Parses one URI-shaped search resource (bare string or `UriComponents`
/// object) into a `Url`.
fn UrlFromSearchResource(Resource:&Value) -> Option<Url> {
	match Resource {
		Value::String(Text) => Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				return Url::parse(External).ok();
			}

			if let Some(Inner) = Object.get("value").and_then(Value::as_str) {
				return Url::parse(Inner).ok();
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

			if let Some(Query) = Object
				.get("query")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
			{
				Text.push('?');

				Text.push_str(Query);
			}

			if let Some(Fragment) = Object
				.get("fragment")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
			{
				Text.push('#');

				Text.push_str(Fragment);
			}

			Url::parse(&Text).ok()
		},

		_ => None,
	}
}

/// Flattens the streamed `$handleFileMatch` batches into deduplicated file
/// URIs.
fn FileSearchUrls(Batches:&[Value]) -> Vec<Url> {
	let mut Seen = HashSet::new();

	let mut URLs = Vec::new();

	for Batch in Batches {
		let Items:Vec<&Value> = match Batch {
			Value::Array(Items) => Items.iter().collect(),

			Value::Null => Vec::new(),

			Other => vec![Other],
		};

		for Item in Items {
			if let Some(URL) = UrlFromSearchResource(Item) {
				if Seen.insert(URL.to_string()) {
					URLs.push(URL);
				}
			}
		}
	}

	URLs
}

/// Flattens the streamed `$handleTextMatch` batches into the returned
/// `IFileMatch`-shaped array, normalising each `resource` to a URI string.
fn TextSearchMatches(Batches:Vec<Value>) -> Value {
	let mut Matches = Vec::new();

	for Batch in Batches {
		match Batch {
			Value::Array(Items) => {
				for mut Item in Items {
					if let Some(Object) = Item.as_object_mut() {
						if let Some(Resource) = Object.get("resource").cloned()
						{
							if let Some(URL) = UrlFromSearchResource(&Resource)
							{
								Object.insert(
									"resource".to_string(),
									Value::String(URL.to_string()),
								);
							}
						}
					}

					Matches.push(Item);
				}
			},

			Value::Null => {},

			Other => Matches.push(Other),
		}
	}

	Value::Array(Matches)
}

/// Looks up the search-provider registration for `Scheme`, returning the
/// provider handle and owning sidecar.
fn SearchRegistration(
	Registry:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::Registry,

	Scheme:&str,
) -> Option<(u64, String)> {
	let Entry = Registry.Get(Scheme)?;

	let Handle = Entry.get("handle").and_then(Value::as_u64).unwrap_or(0);

	let SideCar = Entry
		.get("sidecar")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.unwrap_or("cocoon-main")
		.to_string();

	Some((Handle, SideCar))
}

/// Looks up a canonical-URI or edit-session-identity provider registration for
/// `Scheme`, returning the provider handle and owning sidecar.
fn ProviderRegistration(
	Registry:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::Registry,

	Scheme:&str,
) -> Option<(u32, String)> {
	let Entry = Registry.Get(Scheme)?;

	let Handle =
		Entry.get("handle").and_then(Value::as_u64).unwrap_or(0) as u32;

	let SideCar = Entry
		.get("sidecar")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.unwrap_or(crate::Relay::TARGET)
		.to_string();

	Some((Handle, SideCar))
}

/// Removes the provider registered under `ProviderHandle` from `Registry` and
/// returns its scheme.
fn RemoveProviderByHandle(
	Registry:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::Registry,

	ProviderHandle:u32,
) -> Option<String> {
	for Scheme in Registry.Keys() {
		let Matches = Registry
			.Get(&Scheme)
			.and_then(|Entry| Entry.get("handle").and_then(Value::as_u64))
			== Some(u64::from(ProviderHandle));

		if Matches {
			Registry.Remove(&Scheme);

			return Some(Scheme);
		}
	}

	None
}

/// Builds the vanilla `UriComponents` record for `URI` (no leading `?`/`#` on
/// query/fragment), which `URI.revive` accepts on the ext-host side.
fn URIComponentsOf(URI:&Url) -> Value {
	let RawAuthority = URI.authority();

	let Authority = match RawAuthority.rsplit_once('@') {
		Some((_, Host)) => Host,

		None => RawAuthority,
	};

	json!({
		"$mid": 1,
		"authority": Authority,
		"fragment": URI.fragment().unwrap_or(""),
		"path": URI.path(),
		"query": URI.query().unwrap_or(""),
		"scheme": URI.scheme(),
	})
}

/// Reads a canonical-URI reply (URI components, `{ external }`/`{ value }` or
/// a URL string) into a URL.
fn UrlFromCanonicalValue(Value:&Value) -> Option<Url> {
	match Value {
		Value::String(Text) => Url::parse(Text).ok(),

		_ => WillUriStringOf(Value).and_then(|Text| Url::parse(&Text).ok()),
	}
}

/// Records one provider state transition on the entry keyed by `Scheme`.
fn SetProviderState(
	Registry:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::Registry,

	Scheme:&str,

	State:&str,

	Field:&str,

	Value:Value,
) {
	let _ = Registry.UpdateEntry(Scheme, |Entry| {
		Entry.insert("state".to_string(), json!(State));

		Entry.insert(Field.to_string(), Value);
	});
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

/// Reads the text of `URI` from the open-document mirror, falling back to
/// reading a `file:` URI from disk.
async fn WorkspaceDocumentText(
	Environment:&MountainEnvironment,

	URI:&Url,
) -> Result<String, Error_Common::Enum> {
	let Key = URI.to_string();

	if let Some(Document) =
		Environment.ApplicationState.Feature.Documents.Get(&Key)
	{
		return Ok(Document.GetText());
	}

	let Path = URI.to_file_path().map_err(|_| {
		Error_Common::Enum::FileSystemIO {
			Description:format!("Cannot resolve document text for '{}'", Key),
			Path:PathBuf::from(URI.path()),
		}
	})?;

	std::fs::read_to_string(&Path).map_err(|Error| {
		Error_Common::Enum::FileSystemIO { Description:Error.to_string(), Path }
	})
}

/// Builds a zero-based line range DTO (`[Start, End)` lines).
fn LineRange(Start:usize, End:usize) -> Value {
	json!({
		"end": { "character": 0, "line": End },
		"start": { "character": 0, "line": Start },
	})
}

/// Computes line-level text-diff changes between two documents.
///
/// The common prefix and suffix are trimmed first, then an LCS walk emits
/// contiguous changed blocks. Very large remainders fall back to one coarse
/// block and report `MayBeIncomplete`.
fn TextDiffChanges(
	Original:&[String],

	Modified:&[String],

	IgnoreWhitespace:bool,
) -> (Vec<Common::Workspace::DTO::TextDiffChange>, bool) {
	let Normalize = |Line:&String| {
		if IgnoreWhitespace { Line.trim().to_string() } else { Line.clone() }
	};

	let A:Vec<String> = Original.iter().map(Normalize).collect();

	let B:Vec<String> = Modified.iter().map(Normalize).collect();

	let (N, M) = (A.len(), B.len());

	let mut Prefix = 0usize;

	while Prefix < N && Prefix < M && A[Prefix] == B[Prefix] {
		Prefix += 1;
	}

	let mut Suffix = 0usize;

	while Suffix < N.saturating_sub(Prefix)
		&& Suffix < M.saturating_sub(Prefix)
		&& A[N - 1 - Suffix] == B[M - 1 - Suffix]
	{
		Suffix += 1;
	}

	let (ALen, BLen) = (N - Prefix - Suffix, M - Prefix - Suffix);

	let mut Changes = Vec::new();

	if ALen == 0 && BLen == 0 {
		return (Changes, false);
	}

	if ALen > 2000 || BLen > 2000 {
		Changes.push(Common::Workspace::DTO::TextDiffChange {
			InnerChanges:None,

			ModifiedRange:LineRange(Prefix, M - Suffix),

			OriginalRange:LineRange(Prefix, N - Suffix),
		});

		return (Changes, true);
	}

	let A = &A[Prefix..N - Suffix];

	let B = &B[Prefix..M - Suffix];

	let mut Table = vec![vec![0u32; BLen + 1]; ALen + 1];

	for I in (0..ALen).rev() {
		for J in (0..BLen).rev() {
			Table[I][J] = if A[I] == B[J] {
				Table[I + 1][J + 1] + 1
			} else {
				Table[I + 1][J].max(Table[I][J + 1])
			};
		}
	}

	let (mut I, mut J) = (0usize, 0usize);

	while I < ALen || J < BLen {
		if I < ALen && J < BLen && A[I] == B[J] {
			I += 1;

			J += 1;

			continue;
		}

		let (StartI, StartJ) = (I, J);

		while I < ALen || J < BLen {
			if I < ALen && J < BLen && A[I] == B[J] {
				break;
			}

			if I < ALen && (J >= BLen || Table[I + 1][J] >= Table[I][J + 1]) {
				I += 1;
			} else if J < BLen {
				J += 1;
			} else {
				break;
			}
		}

		Changes.push(Common::Workspace::DTO::TextDiffChange {
			InnerChanges:None,

			ModifiedRange:LineRange(Prefix + StartJ, Prefix + J),

			OriginalRange:LineRange(Prefix + StartI, Prefix + I),
		});
	}

	(Changes, false)
}

/// Extracts raw bytes from a decoded content DTO (`Uint8Array` array, text or
/// `{ value }` carrier).
fn DecodeContentBytes(Content:&Value) -> Vec<u8> {
	match Content {
		Value::Array(Items) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
				.collect()
		},

		Value::String(Text) => Text.clone().into_bytes(),

		Value::Object(Object) => {
			match Object.get("value") {
				Some(Value::Array(_)) => {
					DecodeContentBytes(
						Object.get("value").unwrap_or(&Value::Null),
					)
				},

				Some(Value::String(Text)) => {
					use base64::Engine as _;

					base64::engine::general_purpose::STANDARD
						.decode(Text)
						.unwrap_or_else(|_| Text.clone().into_bytes())
				},

				_ => Vec::new(),
			}
		},

		_ => Vec::new(),
	}
}

/// Decodes `Bytes` according to the `encoding` option (utf8 default,
/// utf16le/utf-16le, latin1/iso8859-1).
fn DecodeWithEncoding(Bytes:&[u8], Encoding:Option<&str>) -> String {
	match Encoding.map(str::to_ascii_lowercase).as_deref() {
		Some("utf16le") | Some("utf-16le") => {
			let Units:Vec<u16> = Bytes
				.chunks_exact(2)
				.map(|Chunk| u16::from_le_bytes([Chunk[0], Chunk[1]]))
				.collect();

			String::from_utf16_lossy(&Units)
		},

		Some("latin1") | Some("iso8859-1") | Some("iso-8859-1") => {
			Bytes.iter().map(|Byte| *Byte as char).collect()
		},

		_ => String::from_utf8_lossy(Bytes).to_string(),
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

					if Persisted {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$onDidGrantWorkspaceTrust".to_string(),
							serde_json::json!({}),
						)
						.await;
					}

					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidChangeWorkspaceTrustedFolders".to_string(),
						serde_json::json!({ "trusted": Persisted }),
					)
					.await;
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
		let BeforeHydration = self.ApplicationState.Workspace.GetTrustStatus();

		if let Some(Persisted) = LoadPersistedWorkspaceTrust(self).await {
			if Persisted != BeforeHydration {
				self.ApplicationState.Workspace.SetTrustStatus(Persisted);

				if Persisted {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidGrantWorkspaceTrust".to_string(),
						serde_json::json!({}),
					)
					.await;
				}

				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidChangeWorkspaceTrustedFolders".to_string(),
					serde_json::json!({ "trusted": Persisted }),
				)
				.await;
			}
		}

		// Remember the decision before prompting so the extension-host trust
		// notifications fire only on an actual transition.
		let WasTrusted = self.ApplicationState.Workspace.GetTrustStatus();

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

		if Trusted != WasTrusted {
			// Mirror the transition to the extension host.
			// `$onDidGrantWorkspaceTrust` fires only when trust is granted
			// (false -> true); `$onDidChangeWorkspaceTrustedFolders` fires on
			// every trust change.
			if Trusted {
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidGrantWorkspaceTrust".to_string(),
					serde_json::json!({}),
				)
				.await;
			}

			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$onDidChangeWorkspaceTrustedFolders".to_string(),
				serde_json::json!({ "trusted": Trusted }),
			)
			.await;
		}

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
	async fn GetRootPath(&self) -> Result<Option<String>, Error_Common::Enum> {
		let Folders = self.ApplicationState.Workspace.GetWorkSpaceFolders();

		match Folders.as_slice() {
			[Single] => {
				Ok(Single
					.URI
					.to_file_path()
					.ok()
					.map(|Path| Path.to_string_lossy().into_owned()))
			},

			_ => Ok(None),
		}
	}

	/// Returns the open documents from the document mirror as JSON values.
	async fn GetTextDocuments(&self) -> Result<Vec<Value>, Error_Common::Enum> {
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
			(Some((FolderURI, ..)), Ok(FilePath)) => {
				match FolderURI.to_file_path() {
					Ok(FolderPath) => {
						match FilePath.strip_prefix(&FolderPath) {
							Ok(Rel) => Rel.to_string_lossy().replace('\\', "/"),

							Err(_) => {
								FilePath.to_string_lossy().replace('\\', "/")
							},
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
	/// answers from the workspace trust state. For a non-`file` URI whose
	/// scheme has a registered canonical-URI provider, the canonical URI is
	/// requested through the provider first (workspace-trust canonicalization);
	/// the answer itself remains the workspace-level trust flag.
	async fn IsResourceTrusted(
		&self,

		URI:Url,
	) -> Result<bool, Error_Common::Enum> {
		let Canonical = self.CanonicalUriForTrust(&URI).await;

		if Canonical != URI {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] IsResourceTrusted canonical {} -> {}",
				URI,
				Canonical
			);
		}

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
		let Pattern = ExtractGlobPattern(&GlobPattern);

		let Root = match ExtractRelativeBase(&GlobPattern) {
			Some(Base) => PathBuf::from(Base),

			None => {
				self.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.first()
					.and_then(|Folder| Folder.URI.to_file_path().ok())
					.ok_or_else(|| {
						Error_Common::Enum::InvalidArgument {
							ArgumentName:"GlobPattern".into(),
							Reason:
								"CreateFileSystemWatcher requires a workspace \
					         folder or a RelativePattern base"
									.into(),
						}
					})?
			},
		};

		let ID = self.ApplicationState.GetNextProviderHandle();

		let Filter = crate::Environment::FileWatcherProvider::WatchFilter {
			IgnoreChange,

			IgnoreCreate,

			IgnoreDelete,
		};

		self.RegisterFilteredWatcher(
			format!("workspace-watcher:{}", ID),
			Root,
			true,
			Pattern,
			Filter,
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

				Value::Object(Object) => {
					Object
						.get("value")
						.or_else(|| Object.get("external"))
						.or_else(|| Object.get("path"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				},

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

		let AddedURIs:Vec<Url> =
			ParsedAdded.iter().map(|Folder| Folder.URI.clone()).collect();

		Folders.splice(StartIndex..EndIndex, ParsedAdded);

		for (Index, Folder) in Folders.iter_mut().enumerate() {
			Folder.Index = Index;
		}

		if Changed {
			crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify(
				Workspace, Folders,
			);
		}

		for FolderURI in &AddedURIs {
			self.AnnounceWorkspaceFolderIdentity(FolderURI).await;
		}

		Ok(Changed)
	}

	/// Opens a tunnel and records its descriptor in the service registry.
	async fn OpenTunnel(
		&self,

		Options:Value,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = format!("tunnel-{}", State.NextTunnelID.Next());

		let mut Descriptor = match Options.clone() {
			Value::Object(Object) => Value::Object(Object),

			_ => json!({}),
		};

		if let Some(Object) = Descriptor.as_object_mut() {
			Object.insert("id".to_string(), json!(ID));

			Object.insert("options".to_string(), Options);
		}

		State.Tunnels.Insert(ID, Descriptor.clone());

		Ok(Descriptor)
	}

	/// Returns every open tunnel descriptor.
	async fn GetTunnels(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		Ok(self.ApplicationState.Feature.MainThread.Services.Tunnels.Values())
	}

	/// Registers a text-document content provider for `Scheme` in the
	/// language-feature provider registry.
	async fn RegisterTextDocumentContentProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = self
			.RegisterProvider(
				SideCarIdentifier,
				ProviderType::Enum::TextDocumentContent,
				json!({ "scheme": Scheme }),
				json!({ "handle": ProviderHandle }),
				None,
			)
			.await?;

		Ok(())
	}

	/// Registers a task provider for `TaskType` in the task execution state.
	async fn RegisterTaskProvider(
		&self,

		TaskType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = SideCarIdentifier;

		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType);

		Ok(())
	}

	/// Registers a notebook serializer in the notebook feature state.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState.Feature.MainThread.Notebooks.Serializers.Insert(
			ProviderHandle.to_string(),
			json!({
				"handle": ProviderHandle,
				"notebookType": NotebookType,
				"options": Options,
				"sidecar": SideCarIdentifier,
				"viewType": NotebookType,
			}),
		);

		Ok(())
	}

	/// Registers a remote-authority resolver in the language-feature provider
	/// registry.
	async fn RegisterRemoteAuthorityResolver(
		&self,

		AuthorityPrefix:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = self
			.RegisterProvider(
				SideCarIdentifier,
				ProviderType::Enum::RemoteAuthorityResolver,
				json!({ "authorityPrefix": AuthorityPrefix }),
				json!({ "handle": ProviderHandle }),
				None,
			)
			.await?;

		Ok(())
	}

	/// Registers a resource-label formatter.
	async fn RegisterResourceLabelFormatter(
		&self,

		FormatterID:String,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.ResourceLabelFormatters
			.Insert(
				FormatterID.clone(),
				json!({
					"formatterId": FormatterID,
					"options": Options,
				}),
			);

		Ok(())
	}

	/// Registers a file-search provider for `Scheme`.
	async fn RegisterFileSearchProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.FileSearchProviders
			.Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a text-search provider for `Scheme`.
	async fn RegisterTextSearchProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TextSearchProviders
			.Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers the tunnel provider.
	async fn RegisterTunnelProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TunnelProvider
			.Insert(
				"provider".to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a canonical-URI provider for `Scheme`.
	async fn RegisterCanonicalUriProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.CanonicalUriProviders
			.Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
					"state": "registered",
				}),
			);

		Ok(())
	}

	/// Registers an edit-session identity provider for `Scheme`.
	async fn RegisterEditSessionIdentityProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.EditSessionIdentityProviders
			.Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
					"state": "registered",
				}),
			);

		Ok(())
	}

	/// Registers a port-attributes provider.
	async fn RegisterPortAttributesProvider(
		&self,

		PortSelector:Value,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.PortsAttributesProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"portSelector": PortSelector,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a timeline provider for `Scheme`.
	async fn RegisterTimelineProvider(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TimelineProviders
			.Insert(
				Scheme.clone(),
				json!({
					"handle": ProviderHandle,
					"scheme": Scheme,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a workspace timeline provider.
	async fn RegisterWorkspaceTimelineProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.WorkspaceTimelineProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers an AI text-search provider.
	async fn RegisterAITextSearchProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.AITextSearchProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Returns every open workspace folder as a typed
	/// `DTO::WorkspaceFolder`.
	async fn GetWorkSpaceFolders(
		&self,
	) -> Result<Vec<Common::Workspace::DTO::WorkspaceFolder>, Error_Common::Enum>
	{
		Ok(self
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders()
			.into_iter()
			.map(|Folder| {
				Common::Workspace::DTO::WorkspaceFolder {
					Index:Folder.Index,

					Name:Folder.Name,

					URI:Folder.URI,
				}
			})
			.collect())
	}

	/// Resolves the typed workspace folder containing `URI`, or `None`.
	async fn ResolveWorkSpaceFolder(
		&self,

		URI:Url,
	) -> Result<
		Option<Common::Workspace::DTO::WorkspaceFolder>,
		Error_Common::Enum,
	> {
		Ok(self.GetWorkSpaceFolderInfo(URI).await?.map(|(URI, Name, Index)| {
			Common::Workspace::DTO::WorkspaceFolder { Index, Name, URI }
		}))
	}

	/// Computes a line-level diff between the documents at `OriginalURI` and
	/// `ModifiedURI`.
	async fn GetTextDiff(
		&self,

		OriginalURI:Url,

		ModifiedURI:Url,

		Options:Option<Common::Workspace::DTO::TextDiffOptions>,
	) -> Result<Common::Workspace::DTO::TextDiffResponse, Error_Common::Enum>
	{
		let OriginalText = WorkspaceDocumentText(self, &OriginalURI).await?;

		let ModifiedText = WorkspaceDocumentText(self, &ModifiedURI).await?;

		let SplitLines = |Text:&str| -> Vec<String> {
			Text.split('\n')
				.map(|Line| Line.trim_end_matches('\r').to_string())
				.collect()
		};

		let IgnoreWhitespace = Options
			.as_ref()
			.and_then(|Each| Each.IgnoreTrimWhitespace)
			.unwrap_or(false);

		let (Changes, MayBeIncomplete) = TextDiffChanges(
			&SplitLines(&OriginalText),
			&SplitLines(&ModifiedText),
			IgnoreWhitespace,
		);

		Ok(Common::Workspace::DTO::TextDiffResponse {
			Changes,

			Complete:Common::Workspace::DTO::TextDiffComplete {
				Identical:OriginalText == ModifiedText,

				MayBeIncomplete,

				Moves:Vec::new(),
			},
		})
	}

	/// Returns the exec-server descriptor for `Authority`.
	///
	/// Local (empty) authorities answer `None`; a non-empty authority answers
	/// `Some` with `Available: false` because no remote exec server is
	/// registered in this environment.
	async fn GetRemoteExecServer(
		&self,

		Authority:String,
	) -> Result<
		Option<Common::Workspace::DTO::RemoteExecServer>,
		Error_Common::Enum,
	> {
		if Authority.trim().is_empty() {
			return Ok(None);
		}

		Ok(Some(Common::Workspace::DTO::RemoteExecServer {
			Authority,

			Available:false,

			Environment:None,
		}))
	}

	/// Decodes `Content` bytes into text using the requested encoding.
	async fn Decode(
		&self,

		Content:Value,

		Options:Option<Value>,
	) -> Result<String, Error_Common::Enum> {
		let Encoding = Options
			.as_ref()
			.and_then(|Each| Each.get("encoding"))
			.and_then(Value::as_str);

		let Bytes = DecodeContentBytes(&Content);

		Ok(DecodeWithEncoding(&Bytes, Encoding))
	}

	/// Encodes `Content` into a byte-array JSON value using the requested
	/// encoding.
	async fn Encode(
		&self,

		Content:String,

		Options:Option<Value>,
	) -> Result<Value, Error_Common::Enum> {
		let Encoding = Options
			.as_ref()
			.and_then(|Each| Each.get("encoding"))
			.and_then(Value::as_str)
			.map(str::to_ascii_lowercase);

		let Bytes:Vec<u8> = match Encoding.as_deref() {
			Some("utf16le") | Some("utf-16le") => {
				Content
					.encode_utf16()
					.flat_map(|Unit| Unit.to_le_bytes())
					.collect()
			},

			Some("latin1") | Some("iso8859-1") | Some("iso-8859-1") => {
				Content.chars().map(|Each| Each as u8).collect()
			},

			_ => Content.into_bytes(),
		};

		Ok(Value::Array(Bytes.into_iter().map(|Byte| json!(Byte)).collect()))
	}

	/// Finds files matching several glob patterns using `findFiles2` options.
	async fn FindFiles2(
		&self,

		Patterns:Vec<Value>,

		Options:Option<Common::Workspace::DTO::FindFiles2Options>,
	) -> Result<Vec<Url>, Error_Common::Enum> {
		let OptionsRef = Options.as_ref();

		let MaxResults = OptionsRef.and_then(|Each| Each.MaxResults);

		let UseIgnoreFiles = OptionsRef
			.and_then(|Each| Each.UseIgnoreFiles.as_ref())
			.and_then(Value::as_bool)
			.unwrap_or(true);

		let FollowSymlinks =
			OptionsRef.and_then(|Each| Each.FollowSymlinks).unwrap_or(false);

		let Exclude = OptionsRef
			.and_then(|Each| Each.Exclude.as_ref())
			.and_then(|List| List.first())
			.cloned();

		let mut Results:Vec<Url> = Vec::new();

		let mut Seen = std::collections::HashSet::new();

		for Pattern in Patterns {
			let PatternValue = match Pattern {
				Value::String(Text) => Value::String(Text),

				Other => {
					Other
						.get("pattern")
						.or_else(|| Other.get("value"))
						.cloned()
						.unwrap_or(Value::Null)
				},
			};

			if PatternValue.is_null() {
				continue;
			}

			let Found = self
				.FindFilesInWorkSpace(
					PatternValue,
					Exclude.clone(),
					MaxResults,
					UseIgnoreFiles,
					FollowSymlinks,
				)
				.await?;

			for URI in Found {
				if Seen.insert(URI.to_string()) {
					Results.push(URI);
				}
			}

			if let Some(Max) = MaxResults {
				if Results.len() >= Max {
					Results.truncate(Max);

					break;
				}
			}
		}

		Ok(Results)
	}

	/// Atomically applies a sequence of workspace edits, stopping at the first
	/// step that does not fully apply.
	async fn ApplyEditSequence(
		&self,

		Steps:Vec<Common::Workspace::DTO::WorkspaceEditUndoStep>,
	) -> Result<bool, Error_Common::Enum> {
		for Step in Steps {
			let Edit:Struct = serde_json::from_value(Step.Edit)?;

			if !self.ApplyWorkSpaceEdit(Edit).await? {
				return Ok(false);
			}
		}

		Ok(true)
	}

	/// Subscribes to `workspace.onWillSaveTextDocument`.
	async fn OnWillSaveTextDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onWillSaveTextDocument",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillCreateFiles`.
	async fn OnWillCreateFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onWillCreateFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidCreateFiles`.
	async fn OnDidCreateFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidCreateFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillDeleteFiles`.
	async fn OnWillDeleteFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onWillDeleteFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidDeleteFiles`.
	async fn OnDidDeleteFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidDeleteFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onWillRenameFiles`.
	async fn OnWillRenameFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onWillRenameFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidRenameFiles`.
	async fn OnDidRenameFiles(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidRenameFiles",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidChangeWorkspaceFolders`.
	async fn OnDidChangeWorkspaceFolders(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidChangeWorkspaceFolders",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to `workspace.onDidGrantWorkspaceTrust`.
	async fn OnDidGrantWorkspaceTrust(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidGrantWorkspaceTrust",

			ListenerHandle,
		);

		Ok(())
	}

	/// Invokes the file-search provider registered for `Scheme`; `file` runs
	/// the local workspace walk, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed file matches.
	async fn InvokeFileSearchProvider(
		&self,

		Scheme:String,

		Query:Common::Workspace::DTO::FileSearchQuery,

		Options:Common::Workspace::DTO::FileSearchOptions,
	) -> Result<Vec<Url>, Error_Common::Enum> {
		if Scheme == "file" || Scheme.is_empty() {
			let Pattern = if !Query.Pattern.is_empty() {
				Query.Pattern
			} else {
				Options.Search.Includes.first().cloned().unwrap_or_default()
			};

			let Exclude =
				Options.Search.Excludes.first().map(|Pattern| json!(Pattern));

			return self
				.FindFilesInWorkSpace(
					json!(Pattern),
					Exclude,
					Options.MaxResults.map(|Max| Max as usize),
					Options.Search.UseIgnoreFiles,
					Options.Search.FollowSymlinks,
				)
				.await;
		}

		let (Handle, SideCar) = SearchRegistration(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.FileSearchProviders,
			&Scheme,
		)
		.ok_or_else(|| {
			Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Workspace::InvokeFileSearchProvider('{}')",
					Scheme
				),
			}
		})?;

		let FolderQueries = SearchFolderQueries(self, &Options.Search, None);

		if FolderQueries.is_empty() {
			return Ok(Vec::new());
		}

		let IncludeMap = SearchGlobMap(&Options.Search.Includes);

		let ExcludeMap = SearchGlobMap(&Options.Search.Excludes);

		let mut RawQuery = json!({
			"filePattern": Query.Pattern,
			"folderQueries": FolderQueries,
			"type": 1,
		});

		if let Some(Object) = RawQuery.as_object_mut() {
			if let Some(MaxResults) = Options.MaxResults {
				Object.insert("maxResults".to_string(), json!(MaxResults));
			}

			if let Some(CacheKey) = SearchCacheKey(&Options.Session) {
				Object.insert("cacheKey".to_string(), json!(CacheKey));
			}

			if !IncludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("includePattern".to_string(), IncludeMap);
			}

			if !ExcludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("excludePattern".to_string(), ExcludeMap);
			}
		}

		let Session = OpenSearchInvocation(Handle);

		let _SessionGuard = SearchSessionGuard(Session);

		let Payload = json!({
			"handle": Handle,
			"query": RawQuery,
			"scheme": Scheme.clone(),
			"session": Session,
		});

		let Outcome = crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"search.provideFileSearchResults".to_string(),
			Payload,
			SearchInvocationTimeoutMilliseconds,
		)
		.await;

		let Batches = SettleSearchInvocation(Session).await;

		match Outcome {
			Ok(_) => Ok(FileSearchUrls(&Batches)),

			Err(Error) => {
				Err(Error_Common::Enum::IPCError {
					Description:format!(
						"Workspace::InvokeFileSearchProvider('{}'): {}",
						Scheme, Error
					),
				})
			},
		}
	}

	/// Invokes the text-search provider registered for `Scheme`; `file` runs
	/// the local text search, a non-`file` scheme forwards to the owning
	/// extension host and collects its streamed text matches.
	async fn InvokeTextSearchProvider(
		&self,

		Scheme:String,

		Query:Common::Workspace::DTO::TextSearchQuery,

		Options:Common::Workspace::DTO::TextSearchOptions,
	) -> Result<Value, Error_Common::Enum> {
		if Scheme == "file" || Scheme.is_empty() {
			let QueryValue = json!({
				"is_case_sensitive": Query.IsCaseSensitive,
				"is_multiline": Query.IsMultiline,
				"is_reg_exp": Query.IsRegExp,
				"is_word_match": Query.IsWordMatch,
				"pattern": Query.Pattern,
			});

			let OptionsValue = json!({
				"exclude": Options.Search.Excludes,
				"follow_symlinks": Options.Search.FollowSymlinks,
				"include": Options.Search.Includes,
				"max_file_size": Options.MaxFileSize,
				"max_results": Options.MaxResults as usize,
			});

			return Common::Search::Trait::TextSearch(
				self,
				QueryValue,
				OptionsValue,
			)
			.await;
		}

		let (Handle, SideCar) = SearchRegistration(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.TextSearchProviders,
			&Scheme,
		)
		.ok_or_else(|| {
			Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Workspace::InvokeTextSearchProvider('{}')",
					Scheme
				),
			}
		})?;

		let FolderQueries = SearchFolderQueries(
			self,
			&Options.Search,
			Options.Encoding.as_deref(),
		);

		if FolderQueries.is_empty() {
			return Ok(json!([]));
		}

		let IncludeMap = SearchGlobMap(&Options.Search.Includes);

		let ExcludeMap = SearchGlobMap(&Options.Search.Excludes);

		let mut RawQuery = json!({
			"contentPattern": {
				"isCaseSensitive": Query.IsCaseSensitive.unwrap_or(false),
				"isMultiline": Query.IsMultiline.unwrap_or(false),
				"isRegExp": Query.IsRegExp.unwrap_or(false),
				"isWordMatch": Query.IsWordMatch.unwrap_or(false),
				"pattern": Query.Pattern,
			},
			"folderQueries": FolderQueries,
			"maxResults": Options.MaxResults,
			"type": 2,
		});

		if let Some(Object) = RawQuery.as_object_mut() {
			if let Some(MaxFileSize) = Options.MaxFileSize {
				Object.insert("maxFileSize".to_string(), json!(MaxFileSize));
			}

			if let Some(Preview) = &Options.PreviewOptions {
				Object.insert(
					"previewOptions".to_string(),
					json!({
						"charsPerLine": Preview.CharsPerLine,
						"matchLines": Preview.MatchLines,
					}),
				);
			}

			if !IncludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("includePattern".to_string(), IncludeMap);
			}

			if !ExcludeMap.as_object().map(|Map| Map.is_empty()).unwrap_or(true)
			{
				Object.insert("excludePattern".to_string(), ExcludeMap);
			}
		}

		let Session = OpenSearchInvocation(Handle);

		let _SessionGuard = SearchSessionGuard(Session);

		let Payload = json!({
			"handle": Handle,
			"query": RawQuery,
			"scheme": Scheme.clone(),
			"session": Session,
		});

		let Outcome = crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"search.provideTextSearchResults".to_string(),
			Payload,
			SearchInvocationTimeoutMilliseconds,
		)
		.await;

		let Batches = SettleSearchInvocation(Session).await;

		match Outcome {
			Ok(_) => Ok(TextSearchMatches(Batches)),

			Err(Error) => {
				Err(Error_Common::Enum::IPCError {
					Description:format!(
						"Workspace::InvokeTextSearchProvider('{}'): {}",
						Scheme, Error
					),
				})
			},
		}
	}

	/// Subscribes to tunnel changes.
	async fn OnDidChangeTunnels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"workspace.onDidChangeTunnels",

			ListenerHandle,
		);

		Ok(())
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
		crate::VSCode::base::common::uri::URI::file::ToPath(URIString)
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

/// Default participant timeout when `files.participants.timeout` is unset or
/// not a positive number (matches the VS Code default).
const DefaultWillFileOperationTimeoutMilliseconds:u64 = 5_000;

/// Extra transport budget on top of the participant timeout for the
/// `$onWillRunFileOperation` round trip.
const WillFileOperationTransportGraceMilliseconds:u64 = 5_000;

/// Transport timeout for one `ExtHostWorkspace$provideCanonicalUri` request.
const CanonicalUriRequestTimeoutMilliseconds:u64 = 10_000;

/// Transport timeout for one edit-session identity request.
const EditSessionIdentityRequestTimeoutMilliseconds:u64 = 10_000;

/// Default timeout sent to `$onWillCreateEditSessionIdentity` participants.
const DefaultEditSessionIdentityTimeoutMilliseconds:u64 = 10_000;

/// Extra transport budget on top of the identity-creation participant timeout.
const EditSessionIdentityTransportGraceMilliseconds:u64 = 5_000;

/// Reads a URI string from an ext-host URI value (string, `{ external }`,
/// `{ value }` or URI components).
fn WillUriStringOf(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return Some(External.to_string());
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return Some(Text.to_string());
				}
			}

			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut URI = if Authority.is_empty() {
				match Scheme {
					"file" => format!("file://{}", Path),

					_ => format!("{}:{}", Scheme, Path),
				}
			} else {
				format!("{}://{}{}", Scheme, Authority, Path)
			};

			if !Query.is_empty() {
				URI.push('?');

				URI.push_str(Query);
			}

			if !Fragment.is_empty() {
				URI.push('#');

				URI.push_str(Fragment);
			}

			Some(URI)
		},

		_ => None,
	}
}

/// Converts the ext-host `WorkspaceEditDTO` reply of
/// `$onWillRunFileOperation` into the text-edit batch `ApplyWorkSpaceEdit`
/// accepts.
///
/// Only `textEdit` entries are converted; file-operation edits
/// (`oldResource`/`newResource`) are dropped because the applier accepts text
/// edits only.
fn WillWorkspaceEditOf(Reply:&Value) -> Option<Struct> {
	let RawEdits = Reply
		.get("edit")
		.and_then(|Edit| Edit.get("edits"))
		.and_then(Value::as_array)?;

	let mut Grouped:Vec<(Value, Vec<Value>)> = Vec::new();

	for Each in RawEdits {
		let Some(TextEdit) = Each.get("textEdit") else {
			continue;
		};

		let Some(Uri) = Each.get("resource").and_then(WillUriStringOf) else {
			continue;
		};

		let NewText =
			TextEdit.get("text").and_then(Value::as_str).unwrap_or("");

		let Range = TextEdit.get("range").cloned().unwrap_or(Value::Null);

		let Converted = json!({
			"newText": NewText,
			"range": Range,
		});

		match Grouped
			.iter_mut()
			.find(|(Existing, _)| Existing.as_str() == Some(Uri.as_str()))
		{
			Some((_, TextEdits)) => TextEdits.push(Converted),

			None => {
				Grouped.push((Value::String(Uri), vec![Converted]));
			},
		}
	}

	Some(Struct { Edits:Grouped })
}

impl MountainEnvironment {
	/// Removes the canonical-URI provider registered under `ProviderHandle`
	/// from `MainThread.Services.CanonicalUriProviders`.
	pub(crate) fn UnregisterCanonicalUriProvider(
		&self,

		ProviderHandle:u32,
	) -> Option<String> {
		RemoveProviderByHandle(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.CanonicalUriProviders,
			ProviderHandle,
		)
	}

	/// Removes the edit-session identity provider registered under
	/// `ProviderHandle` from
	/// `MainThread.Services.EditSessionIdentityProviders`.
	pub(crate) fn UnregisterEditSessionIdentityProvider(
		&self,

		ProviderHandle:u32,
	) -> Option<String> {
		RemoveProviderByHandle(
			&self
				.ApplicationState
				.Feature
				.MainThread
				.Services
				.EditSessionIdentityProviders,
			ProviderHandle,
		)
	}

	/// Resolves `URI` through the canonical-URI provider registered for its
	/// scheme; returns `URI` unchanged when no provider exists or the reverse
	/// call fails. Plain `file` URIs are never resolved.
	async fn CanonicalUriForTrust(&self, URI:&Url) -> Url {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if URI.scheme() == "file"
			|| ProviderRegistration(&State.CanonicalUriProviders, URI.scheme())
				.is_none()
		{
			return URI.clone();
		}

		match self.ProvideCanonicalUri(URI, URI.scheme()).await {
			Some(Reply) => {
				match UrlFromCanonicalValue(&Reply) {
					Some(Canonical) => Canonical,

					None => URI.clone(),
				}
			},

			None => URI.clone(),
		}
	}

	/// Sends `ExtHostWorkspace$provideCanonicalUri(uri, targetScheme, token)`
	/// to the provider sidecar registered for the URI scheme and records the
	/// `registered -> requested -> replied/failed` state transition.
	pub(crate) async fn ProvideCanonicalUri(
		&self,

		URI:&Url,

		TargetScheme:&str,
	) -> Option<Value> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = URI.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.CanonicalUriProviders, Scheme)?;

		let Request = json!({
			"targetScheme": TargetScheme,
			"uri": URIComponentsOf(URI),
		});

		SetProviderState(
			&State.CanonicalUriProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$provideCanonicalUri".to_string(),
			Request,
			CanonicalUriRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) if Reply.is_null() => {
				SetProviderState(
					&State.CanonicalUriProviders,
					Scheme,
					"replied",
					"canonicalUri",
					Value::Null,
				);

				None
			},

			Ok(Reply) => {
				SetProviderState(
					&State.CanonicalUriProviders,
					Scheme,
					"replied",
					"canonicalUri",
					Reply.clone(),
				);

				Some(Reply)
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$provideCanonicalUri failed for {}: {}",
					URI,
					Error
				);

				SetProviderState(
					&State.CanonicalUriProviders,
					Scheme,
					"failed",
					"lastError",
					json!(Error.to_string()),
				);

				None
			},
		}
	}

	/// Sends `ExtHostWorkspace$getEditSessionIdentifier(workspaceFolder,
	/// token)` to the identity provider sidecar registered for the folder
	/// scheme, records the reply and stores the identity per folder URI.
	pub(crate) async fn GetEditSessionIdentifier(
		&self,

		Folder:&Url,
	) -> Option<String> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)?;

		let Request = json!({ "workspaceFolder": URIComponentsOf(Folder) });

		SetProviderState(
			&State.EditSessionIdentityProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$getEditSessionIdentifier".to_string(),
			Request,
			EditSessionIdentityRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) => {
				let Identity = Reply
					.as_str()
					.filter(|Text| !Text.is_empty())
					.map(str::to_string);

				let IdentityValue = json!(Identity.clone());

				let _ = State.EditSessionIdentityProviders.UpdateEntry(
					Scheme,
					|Entry| {
						Entry.insert("state".to_string(), json!("replied"));

						Entry.insert(
							"lastIdentity".to_string(),
							IdentityValue.clone(),
						);

						match Entry
							.get_mut("identities")
							.and_then(Value::as_object_mut)
						{
							Some(Identities) => {
								Identities.insert(
									Folder.as_str().to_string(),
									IdentityValue,
								);
							},

							None => {
								let mut Identities = serde_json::Map::new();

								Identities.insert(
									Folder.as_str().to_string(),
									IdentityValue,
								);

								Entry.insert(
									"identities".to_string(),
									Value::Object(Identities),
								);
							},
						}
					},
				);

				Identity
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$getEditSessionIdentifier failed for {}: {}",
					Folder,
					Error
				);

				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"failed",
					"lastError",
					json!(Error.to_string()),
				);

				None
			},
		}
	}

	/// Sends `ExtHostWorkspace$provideEditSessionIdentityMatch(workspaceFolder,
	/// identity1, identity2, token)` and records `matched`/`failed`.
	pub(crate) async fn MatchEditSessionIdentity(
		&self,

		Folder:&Url,

		Identity1:&str,

		Identity2:&str,
	) -> Option<Value> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let (_, SideCar) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)?;

		let Request = json!({
			"identity1": Identity1,
			"identity2": Identity2,
			"workspaceFolder": URIComponentsOf(Folder),
		});

		SetProviderState(
			&State.EditSessionIdentityProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$provideEditSessionIdentityMatch".to_string(),
			Request,
			EditSessionIdentityRequestTimeoutMilliseconds,
		)
		.await
		{
			Ok(Reply) if Reply.is_null() => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"matched",
					"lastMatch",
					Value::Null,
				);

				None
			},

			Ok(Reply) => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"matched",
					"lastMatch",
					Reply.clone(),
				);

				Some(Reply)
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$provideEditSessionIdentityMatch failed for {}: {}",
					Folder,
					Error
				);

				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"failed",
					"lastError",
					json!(Error.to_string()),
				);

				None
			},
		}
	}

	/// Sends `ExtHostWorkspace$onWillCreateEditSessionIdentity(workspaceFolder,
	/// token, timeout)` and records `replied`/`failed`; returns whether the
	/// ext host acknowledged the participant event.
	pub(crate) async fn WillCreateEditSessionIdentity(
		&self,

		Folder:&Url,

		TimeoutMilliseconds:u64,
	) -> bool {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Scheme = Folder.scheme();

		let Some((_, SideCar)) =
			ProviderRegistration(&State.EditSessionIdentityProviders, Scheme)
		else {
			return false;
		};

		let Timeout = if TimeoutMilliseconds == 0 {
			DefaultEditSessionIdentityTimeoutMilliseconds
		} else {
			TimeoutMilliseconds
		};

		let Request = json!({
			"timeout": Timeout,
			"workspaceFolder": URIComponentsOf(Folder),
		});

		SetProviderState(
			&State.EditSessionIdentityProviders,
			Scheme,
			"requested",
			"lastRequest",
			Request.clone(),
		);

		match crate::Vine::Client::SendRequest::Fn(
			&SideCar,
			"ExtHostWorkspace$onWillCreateEditSessionIdentity".to_string(),
			Request,
			Timeout
				.saturating_add(EditSessionIdentityTransportGraceMilliseconds),
		)
		.await
		{
			Ok(_) => {
				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"replied",
					"lastWillCreate",
					json!(true),
				);

				true
			},

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] \
					 ExtHostWorkspace$onWillCreateEditSessionIdentity failed for {}: {}",
					Folder,
					Error
				);

				SetProviderState(
					&State.EditSessionIdentityProviders,
					Scheme,
					"failed",
					"lastError",
					json!(Error.to_string()),
				);

				false
			},
		}
	}

	/// Runs the edit-session identity creation path for one added workspace
	/// folder: `$onWillCreateEditSessionIdentity` participants, then
	/// `$getEditSessionIdentifier`, then `$provideEditSessionIdentityMatch`
	/// against every different identity already recorded for another folder of
	/// the same scheme. Best-effort; no-op when no identity provider is
	/// registered for the folder scheme.
	pub(crate) async fn AnnounceWorkspaceFolderIdentity(&self, Folder:&Url) {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if ProviderRegistration(
			&State.EditSessionIdentityProviders,
			Folder.scheme(),
		)
		.is_none()
		{
			return;
		}

		let _ = self
			.WillCreateEditSessionIdentity(
				Folder,
				DefaultEditSessionIdentityTimeoutMilliseconds,
			)
			.await;

		let Previous = State
			.EditSessionIdentityProviders
			.Get(Folder.scheme())
			.and_then(|Entry| Entry.get("identities").cloned())
			.and_then(|Value| Value.as_object().cloned())
			.and_then(|Identities| {
				Identities
					.get(Folder.as_str())
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string)
			});

		let Some(Identity) = self.GetEditSessionIdentifier(Folder).await else {
			return;
		};

		if let Some(PreviousIdentity) = Previous {
			if PreviousIdentity != Identity {
				let _ = self
					.MatchEditSessionIdentity(
						Folder,
						&Identity,
						&PreviousIdentity,
					)
					.await;
			}
		}

		let Known:Vec<(String, String)> = State
			.EditSessionIdentityProviders
			.Get(Folder.scheme())
			.and_then(|Entry| Entry.get("identities").cloned())
			.and_then(|Value| Value.as_object().cloned())
			.map(|Identities| {
				Identities
					.into_iter()
					.filter_map(|(FolderURI, Identity)| {
						Identity
							.as_str()
							.filter(|Text| !Text.is_empty())
							.map(|Text| (FolderURI, Text.to_string()))
					})
					.collect()
			})
			.unwrap_or_default();

		for (OtherFolder, OtherIdentity) in Known {
			if OtherFolder == Folder.as_str() || OtherIdentity == Identity {
				continue;
			}

			let _ = self
				.MatchEditSessionIdentity(Folder, &Identity, &OtherIdentity)
				.await;
		}
	}

	/// Runs the `workspace.onWill*Files` participants for one real file
	/// operation through Cocoon's `$onWillRunFileOperation` request, applies
	/// the returned text edits, and returns the participant extension names.
	///
	/// The timeout comes from `files.participants.timeout` (default 5 s) and
	/// the request gets an extra transport grace. Never fails the operation: a
	/// missing extension host, a transport error or a malformed reply is
	/// logged and returns an empty participant list.
	pub(crate) async fn RunWillFileOperation(
		&self,

		Operation:u32,

		Files:Vec<Value>,
	) -> Vec<String> {
		if !crate::Vine::Client::IsClientConnected::Fn(crate::Relay::TARGET) {
			return Vec::new();
		}

		let Timeout = match self
			.GetConfigurationValue(
				Some("files.participants.timeout".to_string()),
				Overrides::Struct::default(),
			)
			.await
		{
			Ok(Value::Number(Number)) => {
				Number
					.as_u64()
					.filter(|Milliseconds| *Milliseconds > 0)
					.unwrap_or(DefaultWillFileOperationTimeoutMilliseconds)
			},

			_ => DefaultWillFileOperationTimeoutMilliseconds,
		};

		let Reply = match crate::Vine::Client::SendRequest::Fn(
			&crate::Relay::TARGET.to_string(),
			"$onWillRunFileOperation".to_string(),
			json!({
				"files": Files,
				"operation": Operation,
				"timeout": Timeout,
			}),
			Timeout.saturating_add(WillFileOperationTransportGraceMilliseconds),
		)
		.await
		{
			Ok(Reply) => Reply,

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] $onWillRunFileOperation failed \
					 for operation {}: {}",
					Operation,
					Error
				);

				return Vec::new();
			},
		};

		let Participants:Vec<String> = Reply
			.get("extensionNames")
			.and_then(Value::as_array)
			.map(|Names| {
				Names
					.iter()
					.filter_map(Value::as_str)
					.map(str::to_string)
					.collect()
			})
			.unwrap_or_default();

		if !Participants.is_empty() {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] file operation {} participants: {}",
				Operation,
				Participants.join(", ")
			);
		}

		if let Some(Edit) = WillWorkspaceEditOf(&Reply) {
			if !Edit.Edits.is_empty() {
				match self.ApplyWorkSpaceEdit(Edit).await {
					Ok(true) => {},

					Ok(false) => {
						dev_log!(
							"workspaces",
							"warn: [WorkspaceProvider] participant edit for \
							 operation {} was only partially applied",
							Operation
						);
					},

					Err(Error) => {
						dev_log!(
							"workspaces",
							"warn: [WorkspaceProvider] participant edit for \
							 operation {} failed: {}",
							Operation,
							Error
						);
					},
				}
			}
		}

		Participants
	}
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
