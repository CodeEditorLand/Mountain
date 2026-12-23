//! # LibraryMountain::Environment::FileWatcherProvider: file watcher provider
//!
//! ## Contract
//!
//! - `FileSystem::Watcher::Trait` for `MountainEnvironment`: `notify`-based
//!   watchers feed a single forwarder task that sends `$fileWatcher:event`
//!   notifications to `cocoon-main` and emits `sky://vfs/fileChange`; events
//!   are debounced per `(handle, path, kind)` for 100 ms. The Cocoon payload
//!   is the vanilla `FileSystemEvents` shape
//!   (`{ created, changed, deleted }` per-kind `file:` URI arrays plus
//!   `session` for `fs-event-<session>` handles) with `handle`, `kind` and
//!   `path` retained as legacy-compatible alias fields; the Sky payload stays
//!   the legacy `{ handle, kind, path }` object. Cocoon's `Protocol/Reverse`
//!   adapts both `$fileWatcher:event` and vanilla `$onFileEvent` to
//!   `ExtHostFileSystemEventService.$onFileEvent(events)`.
//! - State machine: `RegisterWatcher`/`RegisterFilteredWatcher` records a
//!   handle (primary, alias or deferred) with its base `Root` and
//!   `WatchFilter`; an event is emitted only for a live handle whose path is
//!   within its root and whose kind is not ignored; `UnregisterWatcher`
//!   disposes the handle (and, for a primary, its aliases). Events for an
//!   unknown/disposed handle or outside the root are dropped with an explicit
//!   warning; unknown unwatch stays an idempotent no-op with a warning.
//! - `MUST` honor `ignoreCreateEvents`/`ignoreChangeEvents`/
//!   `ignoreDeleteEvents` per recipient handle (`WatchFilter`); the vanilla
//!   extension host also filters ignore flags locally because uncorrelated
//!   `$watch` does not transmit them.
//! - `MUST` deduplicate watchers with the same `(root, recursive, pattern)`
//!   triple, aliasing later handles to the primary watcher.
//! - `MUST` treat a watch on an absent path as deferred: record the
//!   registration, log and return `Ok(())` without a live OS watcher, and
//!   re-arm it through `RegisterWatcher` once the path appears.
//! - Refuses watcher creation and non-absent watch failures (mechanism:
//!   `Result` returning `Unknown`); unwatch of an unknown handle is a no-op.
//!
//! ## Limits
//!
//! - The event queue is bounded (4096); excess events are dropped by
//!   `try_send`.
//! - Deferred watchers are re-armed by a 500 ms existence poll per deferred
//!   handle; a path that never appears keeps one lightweight task alive until
//!   `UnregisterWatcher` removes the handle. Dedup/alias handling does not
//!   apply while a registration is still deferred.
//! - A primary unregister disposes its aliases too (they share the single OS
//!   watcher); an alias is not promoted to primary. An extension that aliased
//!   a disposed primary must register again.
//! - Cocoon notifications are coalesced per session and at most one
//!   session-less broadcast is sent per OS event; Sky still receives one
//!   legacy payload per recipient handle.
//! - Base-root matching compares normalized path text (separators, case on
//!   Windows/macOS and `\\?\` prefixes normalized); a symlinked root whose OS
//!   event path is reported under a different canonical spelling is treated as
//!   outside the root and dropped.
//!
//! Cohesive mechanism: WatcherEntry, WatchFilter, WatcherState, the forwarder
//! task and the FileSystem::Watcher::Trait impl share process-wide watcher
//! state.

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::Trait as _,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Interval below which a second (path, kind) event for the same handle is
/// ignored. Tuned for FSEvents coalescing.
const DebounceWindow:Duration = Duration::from_millis(100);

/// Interval at which a deferred registration re-checks whether its root path
/// exists.
const DeferredPollInterval:Duration = Duration::from_millis(500);

/// A registration whose root path did not exist when it was requested. The
/// deferred poller retries `RegisterWatcher` once the path appears.
#[derive(Clone)]
pub struct DeferredWatcher {
	/// Root path that was absent at registration time.
	pub Root:PathBuf,

	/// Whether the eventual watcher should be recursive.
	pub IsRecursive:bool,

	/// Optional glob pattern for the eventual watcher.
	pub Pattern:Option<String>,
}

/// Internal entry tracked per registered watcher. The `Watcher` handle must
/// be kept alive for the lifetime of the registration; dropping it releases
/// the OS resources.
pub struct WatcherEntry {
	/// Live notify watcher; dropping it releases OS resources.
	Watcher:RecommendedWatcher,

	/// Last event time per `(path, kind)` for debouncing.
	LastSeen:HashMap<(PathBuf, &'static str), Instant>,

	/// Base root this watcher was registered for. Events outside this root are
	/// rejected by the forwarder as a defense-in-depth base-URI check.
	Root:PathBuf,
}

/// Per-registration event-kind ignore flags carried from the watch request.
///
/// The vanilla extension host keeps its own `FileSystemWatcher` ignore flags
/// and does not send them through `$watch` for uncorrelated watchers; when a
/// caller does provide them (legacy `FileWatcher.Watch` / `Register` options,
/// workbench registrations, or the correlated `filter` bitmask) Mountain
/// carries and honors them before the IPC hop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WatchFilter {
	/// Suppress create events (`ignoreCreateEvents`).
	pub IgnoreCreate:bool,

	/// Suppress change events (`ignoreChangeEvents`).
	pub IgnoreChange:bool,

	/// Suppress delete events (`ignoreDeleteEvents`).
	pub IgnoreDelete:bool,
}

impl WatchFilter {
	/// Whether `Kind` is suppressed by this registration's ignore flags.
	pub fn Ignores(
		&self,
		Kind:&Common::FileSystem::Watcher::EventKind::Enum,
	) -> bool {
		match Kind {
			Common::FileSystem::Watcher::EventKind::Enum::Create => {
				self.IgnoreCreate
			},

			Common::FileSystem::Watcher::EventKind::Enum::Change => {
				self.IgnoreChange
			},

			Common::FileSystem::Watcher::EventKind::Enum::Delete => {
				self.IgnoreDelete
			},
		}
	}
}

/// Composite key used to detect duplicate watcher registrations. Two
/// extensions (or the same extension activated twice) frequently register
/// the same `(root, recursive, pattern)` triple within milliseconds of
/// each other - the typescript-language-features and git extensions are
/// the worst offenders. Without dedup, each registration spawns its own
/// notify::Watcher with its own kqueue/inotify subscription tree, doubling
/// (or worse) FS-event traffic and burning kernel handles.
type DedupKey = (PathBuf, bool, Option<String>);

/// Lazily-initialised process-wide state for file watching. Instances of the
/// event-forwarder task are singletons keyed on the MountainEnvironment
/// handle. Access through `WatcherState::Get`.
pub struct WatcherState {
	/// Registered watcher entries keyed by handle.
	pub Entries:Arc<Mutex<BBTreeMap<String, WatcherEntry>>>,

	/// Bounded channel feeding the single event-forwarder task.
	pub EventSender:
		TokioMPSC::Sender<Common::FileSystem::Watcher::Event::Struct>,

	/// Maps `(root, recursive, pattern)` to the primary handle that owns
	/// the live OS watcher. Subsequent registrations matching the same
	/// triple are aliased to the primary; only the primary creates a
	/// notify::Watcher.
	pub DedupIndex:Arc<Mutex<BBTreeMap<DedupKey, String>>>,

	/// Reverse index: primary handle → all aliased handles. When the
	/// forwarder task gets an event for a primary, it fans the same
	/// event out to every aliased handle so each extension's
	/// `vscode.workspace.createFileSystemWatcher` callback fires once.
	pub Aliases:Arc<Mutex<BBTreeMap<String, Vec<String>>>>,

	/// Reverse lookup for unregister: any handle (primary or alias) →
	/// its primary. Lets `UnregisterWatcher` clean up alias entries
	/// without scanning the entire `Aliases` map.
	pub HandleToPrimary:Arc<Mutex<BBTreeMap<String, String>>>,

	/// Registrations whose root path was absent. Each entry owns at most one
	/// poller task that re-attempts `RegisterWatcher` when the path appears.
	pub Deferred:Arc<Mutex<BBTreeMap<String, DeferredWatcher>>>,

	/// Per-handle ignore flags (primary, alias and deferred registrations).
	/// Missing entries default to no ignore flags.
	pub Filters:Arc<Mutex<BBTreeMap<String, WatchFilter>>>,
}

impl WatcherState {
	/// Obtain (or create) the global WatcherState. The forwarder task is
	/// spawned on first access. Must be called from within a tokio runtime.
	pub fn Get(env:&MountainEnvironment) -> Arc<WatcherState> {
		use std::sync::OnceLock;

		// One WatcherState per process - the backing notify watchers are
		// cheap and multiplex fine, and we want a single forwarder task.
		static Global:OnceLock<Arc<WatcherState>> = OnceLock::new();

		Global
			.get_or_init(|| {
				// Bounded: a burst (git checkout, build output) drops excess
				// events instead of growing the queue without bound.
				let (tx, mut rx) = TokioMPSC::channel::<
					Common::FileSystem::Watcher::Event::Struct,
				>(4096);

				let state = Arc::new(WatcherState {
					Aliases:Arc::new(Mutex::new(BBTreeMap::new())),
					DedupIndex:Arc::new(Mutex::new(BBTreeMap::new())),
					Deferred:Arc::new(Mutex::new(BBTreeMap::new())),
					Entries:Arc::new(Mutex::new(BBTreeMap::new())),
					EventSender:tx,
					Filters:Arc::new(Mutex::new(BBTreeMap::new())),
					HandleToPrimary:Arc::new(Mutex::new(BBTreeMap::new())),
				});

				// The forwarder task holds a clone of the environment; state
				// is captured by Arc clone for the alias fan-out lookup.
				let env_clone = env.clone();

				let state_clone = state.clone();

				tokio::spawn(async move {
					use tauri::Emitter;

					while let Some(
						Common::FileSystem::Watcher::Event::Struct {
							Handle,
							Kind,
							Path,
						},
					) = rx.recv().await
					{
						let ipc_provider:Arc<dyn IPC::Provider::Trait> =
							env_clone.Require();

						// State-machine guard: the primary entry owns the
						// registration and its base root. An event that was
						// queued before disposal (or for a handle that never
						// registered) is dropped with an explicit warning
						// instead of being delivered to a dead watcher.
						let Root = match state_clone
							.Entries
							.lock()
							.ok()
							.and_then(|Guard| {
								Guard.get(&Handle).map(|Entry| Entry.Root.clone())
							}) {
							Some(Root) => Root,

							None => {
								dev_log!(
									"filewatcher",
									"warn: [FileWatcherProvider] dropping event \
									 for unknown handle={} kind={} path={:?}",
									Handle,
									Kind.AsString(),
									Path
								);

								continue;
							},
						};

						if !PathWithinRoot(&Root, &Path) {
							dev_log!(
								"filewatcher",
								"warn: [FileWatcherProvider] dropping event \
								 outside watcher root handle={} root={} \
								 path={:?}",
								Handle,
								Root.display(),
								Path
							);

							continue;
						}

						// Fan events to the primary handle plus every alias
						// registered against it. Without this, the second
						// extension to register a duplicate watcher would
						// silently miss every event.
						let mut Recipients:Vec<String> = vec![Handle.clone()];

						let AliasList = state_clone
							.Aliases
							.lock()
							.ok()
							.and_then(|Guard| Guard.get(&Handle).cloned());

						if let Some(AliasList) = AliasList {
							Recipients.extend(AliasList);
						}

						// Shared fields computed once per event rather than
						// per recipient.
						let KindString = Kind.AsString();

						let PathString = M!(Path |> Lossy);

						let KindRef = &KindString;

						let PathStringRef = &PathString;

						let PathRef = &Path;

						let IPCProvider = &ipc_provider;

						// Cocoon delivery is keyed by ext-host watcher
						// identity: one notification per session-scoped handle
						// and at most one session-less broadcast for legacy
						// handles. Sky still gets one legacy-shaped event per
						// recipient below.
						let mut SentSessions:Vec<f64> = Vec::new();

						let mut BroadcastSent = false;

						let mut Sends = Vec::new();

						for RecipientHandle in Recipients {
							if !WatcherHandleKnown(&state_clone, &RecipientHandle)
							{
								dev_log!(
									"filewatcher",
									"warn: [FileWatcherProvider] dropping \
									 event for unknown recipient handle={}",
									RecipientHandle
								);

								continue;
							}

							let SkyPayload = json!({
								"handle": &RecipientHandle,
								"kind": KindRef,
								"path": PathStringRef,
							});

							// Dual-emit to Wind/Sky so the Explorer tree,
							// search index, and any other webview-side
							// consumer can react to disk mutations without
							// going through Cocoon. Wind's `TauriChannel`
							// subscribes to `sky://vfs/fileChange` under
							// the localFilesystem channel. Aliased handles
							// each get their own emit so per-handle
							// listeners on the Sky side fire correctly.
							if crate::IPC::WindServiceHandlers::Watcher::Verbose()

							{
								dev_log!(
									"watcher",

									"[Watcher] emit {}",

									SkyEvent::Enum::VFSFileChange.AsStr()
								);
							}

							match (&env_clone.ApplicationHandle).emit(
								SkyEvent::Enum::VFSFileChange.AsStr(),
								&SkyPayload,
							) {
								Err(Error) => {
									dev_log!(
										"filewatcher",
										"warn: [FileWatcherProvider] \
										 sky://vfs/fileChange emit failed: {}",
										Error
									);
								},

								Ok(_) => {},
							}

							// Ignore flags are per handle: a handle that
							// suppresses this kind skips the Cocoon
							// notification while other aliases still receive
							// it.
							if FilterOf(&state_clone, &RecipientHandle)
								.Ignores(&Kind)
							{
								continue;
							}

							let Session = SessionOfHandle(&RecipientHandle);

							if let Some(Session) = Session {
								if SentSessions
									.iter()
									.any(|Existing| *Existing == Session)
								{
									continue;
								}

								SentSessions.push(Session);
							} else {
								if BroadcastSent {
									continue;
								}

								BroadcastSent = true;
							}

							let CocoonPayload = CocoonFileEventPayload(
								&RecipientHandle,
								&Kind,
								&Path,
								Session.is_some(),
							);

							let RecipientForLog = RecipientHandle.clone();

							// Send every recipient's notification
							// concurrently: one event can fan out to many
							// aliased handles and a burst (git checkout,
							// build) must not pay one gRPC round trip per
							// recipient in sequence.
							Sends.push(async move {
								match IPCProvider
									.SendNotificationToSideCar(
										"cocoon-main".to_string(),
										"$fileWatcher:event".to_string(),
										CocoonPayload,
									)
									.await
								{
									Err(error) => {
										dev_log!(
											"filewatcher",
											"warn: [FileWatcherProvider] Failed \
											 to forward event handle={} kind={} \
											 path={:?}: {:?}",
											RecipientForLog,
											KindRef,
											PathRef,
											error
										);
									},

									Ok(_) => {},
								}
							});
						}

						futures::future::join_all(Sends).await;
					}
				});

				state
			})
			.clone()
	}
}

/// Ensures a handle has an entry in the filter map (default: honor every kind).
fn EnsureFilter(State:&Arc<WatcherState>, Handle:&str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		if !Guard.contains_key(Handle) {
			let _ = Guard.insert(Handle.to_string(), WatchFilter::default());
		}
	}
}

/// Removes the filter entry for a disposed handle.
fn RemoveFilter(State:&Arc<WatcherState>, Handle:&str) {
	if let Ok(mut Guard) = State.Filters.lock() {
		let _ = Guard.remove(Handle);
	}
}

/// Reads the filter entry for a handle (default: honor every kind).
fn FilterOf(State:&Arc<WatcherState>, Handle:&str) -> WatchFilter {
	State
		.Filters
		.lock()
		.ok()
		.and_then(|Guard| Guard.get(Handle).copied())
		.unwrap_or_default()
}

/// Whether `Handle` is a live primary, alias or deferred registration.
fn WatcherHandleKnown(State:&Arc<WatcherState>, Handle:&str) -> bool {
	if State
		.Entries
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
	{
		return true;
	}

	if State
		.HandleToPrimary
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
	{
		return true;
	}

	State
		.Deferred
		.lock()
		.ok()
		.map(|Guard| Guard.contains_key(Handle))
		.unwrap_or(false)
}

/// Parses the numeric session from an `fs-event-<session>` handle.
fn SessionOfHandle(Handle:&str) -> Option<f64> {
	let Suffix = Handle.strip_prefix("fs-event-")?;

	if Suffix.is_empty() {
		return None;
	}

	let Session = Suffix.parse::<f64>().ok()?;

	if Session.is_finite() { Some(Session) } else { None }
}

/// Builds a `file:` URI string for `Path`, falling back to the raw path when
/// the URL conversion fails (Cocoon then converts it with `pathToFileURL`).
fn FileUriOf(Path:&std::path::Path) -> String {
	match url::Url::from_file_path(Path) {
		Ok(Url) => Url.to_string(),

		Err(_) => Path.to_string_lossy().to_string(),
	}
}

/// Normalizes a path for textual base-root comparison (separators, Windows
/// extended-length prefixes and UNC spelling).
fn NormalizedPathText(Path:&std::path::Path) -> String {
	let mut Text = Path.to_string_lossy().replace('\\', "/");

	// Windows extended-length prefixes (`\\?\C:\...` / `\\?\UNC\...`) are
	// normalized away so a canonicalized notify path still compares to the
	// caller's root.
	let Stripped = Text.strip_prefix("//?/").map(str::to_string);

	if let Some(Stripped) = Stripped {
		Text = if Stripped.starts_with("UNC/") {
			format!("//{}", Stripped.trim_start_matches("UNC/"))
		} else {
			Stripped
		};
	}

	Text
}

/// Tolerant base-URI check: `Path` must equal `Root` or be below it. Relative
/// roots and non-absolute event paths are left to the OS watcher scope.
fn PathWithinRoot(Root:&std::path::Path, Path:&std::path::Path) -> bool {
	if !Root.is_absolute() || !Path.is_absolute() {
		return true;
	}

	let RootText = NormalizedPathText(Root);

	let PathText = NormalizedPathText(Path);

	let (RootCmp, PathCmp) =
		if cfg!(any(target_os = "windows", target_os = "macos")) {
			(RootText.to_lowercase(), PathText.to_lowercase())
		} else {
			(RootText, PathText)
		};

	let RootTrimmed = RootCmp.trim_end_matches('/');

	if RootTrimmed.is_empty() {
		return PathCmp.starts_with('/');
	}

	if PathCmp == RootTrimmed {
		return true;
	}

	let Prefix = format!("{}/", RootTrimmed);

	PathCmp.starts_with(Prefix.as_str())
}

/// Builds the vanilla `FileSystemEvents` payload Mountain sends to Cocoon.
///
/// The per-kind URI arrays are the narrow exit consumed by
/// `ExtHostFileSystemEventService.$onFileEvent`; `handle`, `kind` and `path`
/// stay in the payload as the legacy-compatible alias fields and `session` is
/// included only for `fs-event-<session>` watchers.
fn CocoonFileEventPayload(
	Handle:&str,
	Kind:&Common::FileSystem::Watcher::EventKind::Enum,
	Path:&std::path::Path,
	IncludeSession:bool,
) -> serde_json::Value {
	let Uri = FileUriOf(Path);

	let (Created, Changed, Deleted) = match Kind {
		Common::FileSystem::Watcher::EventKind::Enum::Create => {
			(vec![Uri], Vec::new(), Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::Enum::Change => {
			(Vec::new(), vec![Uri], Vec::new())
		},

		Common::FileSystem::Watcher::EventKind::Enum::Delete => {
			(Vec::new(), Vec::new(), vec![Uri])
		},
	};

	let mut Payload = json!({
		"changed": Changed,
		"created": Created,
		"deleted": Deleted,
		"handle": Handle,
		"kind": Kind.AsString(),
		"path": Path.to_string_lossy().to_string(),
	});

	if IncludeSession {
		if let Some(Session) = SessionOfHandle(Handle) {
			Payload["session"] = json!(Session);
		}
	}

	Payload
}

/// Maps a `notify` event kind to the exposed watcher event kind.
fn MapEventKind(
	raw:&EventKind,
) -> Option<Common::FileSystem::Watcher::EventKind::Enum> {
	match raw {
		EventKind::Create(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Create)
		},

		EventKind::Modify(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Change)
		},

		EventKind::Remove(_) => {
			Some(Common::FileSystem::Watcher::EventKind::Enum::Delete)
		},

		// Access / Any / Other events are not exposed to extensions.
		_ => None,
	}
}

/// Translate a VS Code glob pattern into a `regex::Regex` so the native
/// watcher can apply the caller's filter before paying for an IPC hop. A
/// small subset of the glob grammar is supported (`**`, `*`, `?`, `[...]`,
/// `{...,...}` alternation) - exactly what TypeScript-language-features and
/// the other ship-time extensions rely on.
fn CompileGlobToRegex(Pattern:&str) -> Option<regex::Regex> {
	let mut Regex = Hosted::Text::Builder::New();

	// Case-insensitive on macOS + Windows where the OS is typically
	// case-insensitive; on case-sensitive Linux filesystems extensions commonly
	// still use lowercase patterns, so the flag is safe across all three
	// targets.
	if cfg!(any(target_os = "macos", target_os = "windows")) {
		Regex.Text("(?i)");
	}

	Regex.Char('^');

	let mut Chars = Pattern.chars().peekable();

	let mut InClass = false;

	while let Some(C) = Chars.next() {
		if InClass {
			if C == ']' {
				InClass = false;
			}

			Regex.Char(C);

			continue;
		}

		match C {
			'*' => {
				if Chars.peek() == Some(&'*') {
					Chars.next();

					if Chars.peek() == Some(&'/') {
						Chars.next();

						Regex.Text("(?:.*/)?");
					} else {
						Regex.Text(".*");
					}
				} else {
					Regex.Text("[^/]*");
				}
			},

			'?' => {
				Regex.Text("[^/]");
			},

			'[' => {
				Regex.Char('[');

				InClass = true;
			},

			'{' => {
				Regex.Text("(?:");
			},

			'}' => {
				Regex.Char(')');
			},

			',' => {
				Regex.Char('|');
			},

			'.' | '+' | '(' | ')' | '^' | '$' | '|' | '\\' => {
				Regex.Char('\\');

				Regex.Char(C);
			},

			_ => {
				Regex.Char(C);
			},
		}
	}

	Regex.Char('$');

	let Regex = Regex.Finish();

	regex::Regex::new(&Regex).ok()
}

/// Records an absent-path registration and starts a poller that re-arms it
/// once `Root` exists. Only the first deferred entry for `Handle` spawns a
/// poller; a repeated absent attempt reuses the existing one.
fn DeferWatcher(
	Environment:&MountainEnvironment,

	State:&Arc<WatcherState>,

	Handle:String,

	Root:PathBuf,

	IsRecursive:bool,

	Pattern:Option<String>,
) {
	let NewlyDeferred = match State.Deferred.lock() {
		Ok(mut Guard) => Guard
			.insert(
				Handle.clone(),
				DeferredWatcher {
					IsRecursive,
					Pattern:Pattern.clone(),
					Root:Root.clone(),
				},
			)
			.is_none(),

		Err(_) => false,
	};

	if !NewlyDeferred {
		return;
	}

	let Environment = Environment.clone();

	let State = State.clone();

	tokio::spawn(async move {
		loop {
			tokio::time::sleep(DeferredPollInterval).await;

			let StillDeferred = State
				.Deferred
				.lock()
				.map(|Guard| Guard.contains_key(&Handle))
				.unwrap_or(false);

			if !StillDeferred {
				return;
			}

			if !Root.exists() {
				continue;
			}

			// Drop the deferred record before re-registering so a success
			// leaves no stale entry and a second absent failure re-records it.
			if let Ok(mut Guard) = State.Deferred.lock() {
				let _ = Guard.remove(&Handle);
			}

			dev_log!(
				"filewatcher",
				"[FileWatcherProvider] deferred watch path appeared; \
				 re-arming handle={} root={}",
				Handle,
				Root.display()
			);

			let ReArmed = Environment
				.RegisterWatcher(
					Handle.clone(),
					Root.clone(),
					IsRecursive,
					Pattern.clone(),
				)
				.await;

			if ReArmed.is_err() {
				RemoveFilter(&State, &Handle);
			}

			return;
		}
	});
}

#[async_trait]
impl Common::FileSystem::Watcher::Trait for MountainEnvironment {
	/// Registers a watcher for `Root`, deduplicating matching registrations.
	///
	/// # Errors
	///
	/// Returns `Err` when the watcher cannot be created or a non-absent watch
	/// fails.
	async fn RegisterWatcher(
		&self,

		Handle:String,

		Root:PathBuf,

		IsRecursive:bool,

		Pattern:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		let state = WatcherState::Get(self);

		// De-dup pass 1: same handle re-registered (cheap idempotency).
		{
			if state
				.Entries
				.lock()
				.map(|Guard| Guard.contains_key(&Handle))
				.unwrap_or(false)
			{
				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] handle={} already registered; \
					 skipping duplicate",
					Handle
				);

				EnsureFilter(&state, &Handle);

				return Ok(());
			}
		}

		// De-dup pass 2: same (root, recursive, pattern) triple already has
		// a primary watcher. The git extension, typescript-language-features,
		// and several `composer.*` extensions all hit this path during boot
		// (observed: `**/composer.json`, `**/composer.lock`, `**/*.md`,
		// `**/package.json` registered twice each within ~50ms). Aliasing
		// avoids the duplicate notify::Watcher / kqueue subscription tree
		// while still fanning events to every aliased handle.
		let DedupKeyValue:DedupKey =
			(Root.clone(), IsRecursive, Pattern.clone());

		{
			let PrimaryHandle = state
				.DedupIndex
				.lock()
				.ok()
				.and_then(|Guard| Guard.get(&DedupKeyValue).cloned());

			if let Some(PrimaryHandle) = PrimaryHandle {
				if let Ok(mut Guard) = state.Aliases.lock() {
					match Guard.get_mut(&PrimaryHandle) {
						Some(List) => List.push(Handle.clone()),

						None => {
							let _ = Guard.insert(
								PrimaryHandle.clone(),
								vec![Handle.clone()],
							);
						},
					}
				}

				if let Ok(mut Guard) = state.HandleToPrimary.lock() {
					let _ = Guard.insert(Handle.clone(), PrimaryHandle.clone());
				}

				EnsureFilter(&state, &Handle);

				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] dedup hit; handle={} aliased \
					 to primary={} root={} pattern={:?}",
					Handle,
					PrimaryHandle,
					Root.display(),
					Pattern
				);

				return Ok(());
			}
		}

		// First registration for this triple. The DedupIndex insert
		// happens AFTER successful OS-watcher creation below so an
		// errored or benign-absent registration doesn't leave a stale
		// dedup entry pointing at a non-existent primary.

		// Fast path for a root that is already absent: record the deferred
		// registration without creating an OS watcher that would fail.
		if !Root.exists() {
			dev_log!(
				"filewatcher",
				"[FileWatcherProvider] watch path absent (deferred) handle={} \
				 root={}",
				Handle,
				Root.display()
			);

			EnsureFilter(&state, &Handle);

			DeferWatcher(self, &state, Handle, Root, IsRecursive, Pattern);

			return Ok(());
		}

		let CompiledPattern = Pattern.as_deref().and_then(CompileGlobToRegex);

		let pattern_for_callback = CompiledPattern.clone();

		// Prepare the per-event callback. It owns clones of the handle and
		// the forwarder channel; debouncing state lives in the entry under
		// the global mutex (fine - the callback is not hot).
		let handle_for_callback = Handle.clone();

		let sender = state.EventSender.clone();

		let entries = state.Entries.clone();

		let mut watcher = notify::recommended_watcher(
			move |event_result:notify::Result<notify::Event>| {
				let Ok(event) = event_result else { return };

				let kind = M!(Let_Some(MapEventKind(&event.kind), kind, {
					return;
				}));

				let kind_tag = kind.AsString();

				// Pattern filter + server-side ignore list - reject early so
				// the event never crosses IPC. The ignore list catches
				// `Target/`, `node_modules/`, `.git/objects/`, `dist/`, etc. -
				// paths that produce thousands of events per cargo / pnpm build
				// but whose contents the editor never surfaces to the user. See
				// `FileWatcherIgnore.rs` for the full list and override hook
				// (`WatchIgnore` env var).
				let matched_paths:Vec<PathBuf> = event
					.paths
					.into_iter()
					.filter(|path| {
						// VS Code glob patterns are written with `/`; normalize
						// Windows `\` separators so the compiled regex matches
						// on every platform.
						let PathString =
							path.to_string_lossy().replace('\\', "/");

						if super::FileWatcherIgnore::Fn(&PathString) {
							return false;
						}

						match &pattern_for_callback {
							Some(re) => re.is_match(&PathString),
							None => true,
						}
					})
					.collect();

				if matched_paths.is_empty() {
					return;
				}

				// Debounce per (handle, path, kind). Lock is uncontested for
				// single-path events; bursts from FSEvents coalesce cleanly.
				let mut final_paths:Vec<PathBuf> =
					Vec::with_capacity(matched_paths.len());

				let Ok(mut Guard) = entries.lock() else {
					return;
				};

				let Some(entry) = Guard.get_mut(&handle_for_callback) else {
					return;
				};

				let now = Instant::now();

				entry.LastSeen.retain(|_, instant| {
					now.duration_since(*instant) < Duration::from_secs(10)
				});

				for path in matched_paths {
					let key = (path.clone(), kind_tag);

					if match entry.LastSeen.get(&key) {
						Some(previous)
							if now.duration_since(*previous)
								< DebounceWindow =>
						{
							false
						},

						_ => {
							entry.LastSeen.insert(key, now);

							true
						},
					} {
						final_paths.push(path);
					}
				}

				drop(Guard);

				for path in final_paths {
					let _ = sender.try_send(
						Common::FileSystem::Watcher::Event::Struct {
							Handle:handle_for_callback.clone(),
							Kind:kind,
							Path:path,
						},
					);
				}
			},
		)
		.map_err(|error| {
			Error_Common::Enum::Unknown {
				Description:format!("FileWatcher create failed: {}", error),
			}
		})?;

		// Watching a non-existent path is a common pattern: extensions
		// register watchers on optional config dirs (`~/.roo/skills-*`,
		// `.vscode/settings.json` in fresh workspaces, ...) that may appear
		// later. `notify` returns `Error::PathNotFound` / "No path was
		// found"; failing the gRPC call counts against Cocoon's circuit
		// breaker - 5 such probes at boot trip the breaker open and
		// cascade into 60s of rejected reads. Drop the watcher and return
		// Ok without recording a handle entry; future events for that path
		// won't fire, but the extension can re-register once the directory
		// appears, just like in stock VS Code.
		let WatchResult = watcher.watch(
			&Root,
			if IsRecursive {
				RecursiveMode::Recursive
			} else {
				RecursiveMode::NonRecursive
			},
		);

		let _ = CompiledPattern;

		match WatchResult {
			Ok(()) => {
				if let Ok(mut Guard) = state.Entries.lock() {
					let _ = Guard.insert(
						Handle.clone(),
						WatcherEntry {
							LastSeen:HashMap::new(),
							Root:Root.clone(),
							Watcher:watcher,
						},
					);
				}

				EnsureFilter(&state, &Handle);

				if let Ok(mut Guard) = state.DedupIndex.lock() {
					if !Guard.contains_key(&DedupKeyValue) {
						let _ =
							Guard.insert(DedupKeyValue.clone(), Handle.clone());
					}
				}

				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] Registered watcher handle={} \
					 root={} recursive={} pattern={:?}",
					Handle,
					Root.display(),
					IsRecursive,
					Pattern
				);

				return Ok(());
			},

			Err(error) => {
				let ErrorString = error.to_string().to_lowercase();

				if ErrorString.contains("no path was found")
					|| ErrorString.contains("no such file or directory")
					|| ErrorString.contains("entity not found")
					|| ErrorString.contains("path not found")
					|| ErrorString.contains("os error 2")
					|| !Root.exists()
				{
					dev_log!(
						"filewatcher",
						"[FileWatcherProvider] watch path absent (deferred) \
						 handle={} root={} err={}",
						Handle,
						Root.display(),
						error
					);

					// Drop the watcher; no live subscription or handle entry
					// is recorded. Record the deferred registration so the
					// poller can re-arm it once the path appears; Unregister
					// removes the deferred record.
					drop(watcher);

					EnsureFilter(&state, &Handle);

					DeferWatcher(
						self,
						&state,
						Handle.clone(),
						Root.clone(),
						IsRecursive,
						Pattern.clone(),
					);

					return Ok(());
				} else {
					return Err(Error_Common::Enum::Unknown {
						Description:format!(
							"FileWatcher watch failed for {}: {}",
							Root.display(),
							error
						),
					});
				}
			},
		}

		dev_log!(
			"filewatcher",
			"[FileWatcherProvider] Registered watcher handle={} root={} \
			 recursive={} pattern={:?}",
			Handle,
			Root.display(),
			IsRecursive,
			Pattern
		);

		Ok(())
	}

	/// Unregisters a watcher handle, removing an alias or the primary entry.
	async fn UnregisterWatcher(
		&self,

		Handle:String,
	) -> Result<(), Error_Common::Enum> {
		let state = WatcherState::Get(self);

		// Drop the per-handle filter state first; every removal path below
		// disposes the handle, and an unknown handle leaves no state behind.
		RemoveFilter(&state, &Handle);

		// Step 0: deferred removal. A handle whose path has not appeared yet
		// has no live watcher; removing its deferred record stops the poller.
		if let Ok(mut Guard) = state.Deferred.lock() {
			if Guard.remove(&Handle).is_some() {
				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] Unregistered deferred handle={}",
					Handle
				);

				return Ok(());
			}
		}

		// Step 1: alias removal. If the handle was aliased to a primary,
		// just remove it from the alias list and the lookup map. The OS
		// watcher stays alive because the primary still owns it.

		match state
			.HandleToPrimary
			.lock()
			.ok()
			.and_then(|mut Guard| Guard.remove(&Handle))
		{
			Some(PrimaryHandle) => {
				if let Ok(mut Guard) = state.Aliases.lock() {
					let Remove = match Guard.get_mut(&PrimaryHandle) {
						Some(AliasList) => {
							AliasList
								.retain(|EntryHandle| EntryHandle != &Handle);

							AliasList.is_empty()
						},

						None => false,
					};

					if Remove {
						let _ = Guard.remove(&PrimaryHandle);
					}
				}

				dev_log!(
					"filewatcher",
					"[FileWatcherProvider] Unregistered alias handle={} \
					 primary={}",
					Handle,
					PrimaryHandle
				);

				return Ok(());
			},

			None => {},
		}

		// Step 2: primary removal. Drop the OS watcher and clear the
		// dedup index entry. Aliases share this OS watcher, so they are
		// disposed with the primary: keeping their handles in the alias
		// maps would report them active and let queued events fan out to
		// dead watchers.
		let PrimaryRemoved = state
			.Entries
			.lock()
			.ok()
			.and_then(|mut Guard| Guard.remove(&Handle))
			.is_some();

		if PrimaryRemoved {
			let AliasList = state
				.Aliases
				.lock()
				.ok()
				.and_then(|mut Guard| Guard.remove(&Handle))
				.unwrap_or_default();

			if !AliasList.is_empty() {
				dev_log!(
					"filewatcher",
					"warn: [FileWatcherProvider] primary handle={} \
					 unregistered with {} aliases; disposing aliases",
					Handle,
					AliasList.len()
				);
			}

			for Alias in AliasList {
				if let Ok(mut Guard) = state.HandleToPrimary.lock() {
					let _ = Guard.remove(&Alias);
				}

				RemoveFilter(&state, &Alias);
			}

			dev_log!(
				"filewatcher",
				"[FileWatcherProvider] Unregistered watcher handle={}",
				Handle
			);
		} else {
			// Unknown handles stay a no-op for idempotent disposal, but the
			// drop is explicit in the log instead of silent.
			dev_log!(
				"filewatcher",
				"warn: [FileWatcherProvider] UnregisterWatcher: unknown \
				 handle={}",
				Handle
			);
		}

		// Clear the dedup-index entry pointing at this primary so a
		// future registration for the same triple opens a fresh OS
		// watcher rather than aliasing to a removed handle.
		if let Ok(mut Guard) = state.DedupIndex.lock() {
			let Keys:Vec<DedupKey> = Guard
				.iter()
				.filter(|(_, PrimaryHandle)| *PrimaryHandle == &Handle)
				.map(|(Key, _)| Key.clone())
				.collect();

			for Key in Keys {
				let _ = Guard.remove(&Key);
			}
		}

		Ok(())
	}
}

impl MountainEnvironment {
	/// Registers a watcher and records its per-handle ignore flags before the
	/// first event can be delivered.
	///
	/// # Errors
	///
	/// Returns the same registration errors as
	/// `Common::FileSystem::Watcher::Trait::RegisterWatcher`.
	pub async fn RegisterFilteredWatcher(
		&self,

		Handle:String,

		Root:PathBuf,

		IsRecursive:bool,

		Pattern:Option<String>,

		Filter:WatchFilter,
	) -> Result<(), Error_Common::Enum> {
		let State = WatcherState::Get(self);

		// Record the filter before the trait registration so the forwarder
		// honors it from the first event. A re-armed deferred handle keeps
		// the caller's current options.
		if let Ok(mut Guard) = State.Filters.lock() {
			let _ = Guard.insert(Handle.clone(), Filter);
		}

		let RegistrationResult =
			<Self as Common::FileSystem::Watcher::Trait>::RegisterWatcher(
				self,
				Handle.clone(),
				Root,
				IsRecursive,
				Pattern,
			)
			.await;

		if RegistrationResult.is_err() && !WatcherHandleKnown(&State, &Handle) {
			RemoveFilter(&State, &Handle);
		}

		RegistrationResult
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Watcher_Maps_Accept_Heap_Keys() {
		let Dedup:Arc<Mutex<BBTreeMap<DedupKey, String>>> =
			Arc::new(Mutex::new(BBTreeMap::new()));

		let Key:DedupKey = (
			PathBuf::from("/tmp/land-watcher-test"),
			true,
			Some("**/*.rs".to_string()),
		);

		{
			let mut Guard = Dedup.lock().expect("dedup lock");

			let _ = Guard.insert(Key.clone(), "primary".to_string());

			assert_eq!(Guard.get(&Key).map(String::as_str), Some("primary"));

			assert_eq!(
				Guard.remove(&Key).as_deref(),
				Some("primary"),
				"heap-keyed dedup index must remove"
			);

			assert!(Guard.is_empty());
		}

		{
			let mut Guard = {
				let Eliminated:Arc<Mutex<BBTreeMap<String, Vec<String>>>> =
					Arc::new(Mutex::new(BBTreeMap::new()));

				Eliminated
			}
			.lock()
			.expect("aliases lock");

			let _ =
				Guard.insert("primary".to_string(), vec!["alias".to_string()]);

			assert_eq!(
				Guard.get("primary").map(Vec::len),
				Some(1),
				"string-keyed aliases map must store and read"
			);
		}
	}
}
