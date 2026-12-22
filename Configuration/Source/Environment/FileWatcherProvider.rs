//! # LibraryMountain::Environment::FileWatcherProvider: file watcher provider
//!
//! ## Contract
//!
//! - `FileSystem::Watcher::Trait` for `MountainEnvironment`: `notify`-based
//!   watchers feed a single forwarder task that sends `$fileWatcher:event`
//!   notifications to `cocoon-main` and emits `sky://vfs/fileChange`; events
//!   are debounced per `(handle, path, kind)` for 100 ms.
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
//! - A primary unregister leaves existing aliases dangling.
//!
//! Cohesive mechanism: WatcherEntry, WatcherState, the forwarder task and the
//! FileSystem::Watcher::Trait impl share process-wide watcher state.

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

						// Send every recipient's notification concurrently:
						// one event can fan out to many aliased handles and
						// a burst (git checkout, build) must not pay one
						// gRPC round trip per recipient in sequence.
						let Sends =
							Recipients.into_iter().map(|RecipientHandle| {
								let Payload = json!({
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
								// Emitting before the send lets the payload
								// move into the notification instead of cloning
								// it.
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
									&Payload,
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

								async move {
									match IPCProvider
										.SendNotificationToSideCar(
											"cocoon-main".to_string(),
											"$fileWatcher:event".to_string(),
											Payload,
										)
										.await
									{
										Err(error) => {
											dev_log!(
												"filewatcher",
												"warn: [FileWatcherProvider] Failed \
											 to forward event handle={} kind={} \
											 path={:?}: {:?}",
												RecipientHandle,
												KindRef,
												PathRef,
												error
											);
										},

										Ok(_) => {},
									}
								}
							});

						futures::future::join_all(Sends).await;
					}
				});

				state
			})
			.clone()
	}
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

			let _ = Environment
				.RegisterWatcher(
					Handle.clone(),
					Root.clone(),
					IsRecursive,
					Pattern.clone(),
				)
				.await;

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
							Watcher:watcher,
						},
					);
				}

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
		// dedup index entry. Any still-aliased handles are left dangling -
		// callers requesting a primary unregister while aliases still
		// exist is unusual but not fatal; the alias entries simply
		// stop receiving events.

		if state
			.Entries
			.lock()
			.ok()
			.and_then(|mut Guard| Guard.remove(&Handle))
			.is_some()
		{
			dev_log!(
				"filewatcher",
				"[FileWatcherProvider] Unregistered watcher handle={}",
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
