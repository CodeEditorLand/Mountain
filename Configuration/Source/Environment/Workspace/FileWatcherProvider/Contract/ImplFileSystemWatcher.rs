//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Contract::ImplFileSystemWatcher: registers a watcher for `Root`, deduplicating matching registrations

#[async_trait]
impl Common::FileSystem::Watcher::ContractWatcher for MountainEnvironment {
	/// Registers a watcher for `Root`, deduplicating matching registrations.
	///
	/// # Errors
	///
	/// Returns `Err` when the watcher cannot be created or a non-absent watch
	/// fails.
	async fn RegisterWatcher(
		&self,

		Handle: String,

		Root: PathBuf,

		IsRecursive: bool,

		Pattern: Option<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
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
		let DedupKeyValue: DedupKey =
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

		let Clock = state.Clock;

		let mut watcher = notify::recommended_watcher(
			move |event_result: notify::Result<notify::Event>| {
				let Ok(event) = event_result else { return };

				let kind = M!(Let_Some(MapEventKind(&event.kind), kind, {
					return;
				}));

				let kind_tag = kind.AsString();

				// Pattern filter + server-side ignore list - reject early so
				// the event never crosses IPC. The ignore list catches
				// `Target/`, `node_modules/`, `.git/objects/`, `dist/`, etc. -
				// paths that produce thousands of events per cargo / pnpm build
				// but whose contents the editor never surfaces to the user. The
				// default segment table and matcher are owned by
				// `Hosted::Watch::Ignore`; `FileWatcherIgnore.rs` only resolves
				// the `WatchIgnore` override hook.
				let matched_paths: Vec<PathBuf> = event
					.paths
					.into_iter()
					.filter(|path| {
						// VS Code glob patterns are written with `/`;
						// normalize Windows `\` separators so the compiled
						// regex matches on every platform.
						let PathString =
							Spatial::Path::Slash::Fn(&path.to_string_lossy());

						if super::super::super::super::FileWatcherIgnore::Fn::Fn(
							&PathString,
						) {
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
				let mut final_paths: Vec<PathBuf> =
					Vec::with_capacity(matched_paths.len());

				let Ok(mut Guard) = entries.lock() else {
					return;
				};

				let Some(entry) = Guard.get_mut(&handle_for_callback) else {
					return;
				};

				let now = Clock.Uptime();

				entry.LastSeen = std::mem::take(&mut entry.LastSeen)
					.into_iter()
					.filter(|(_, instant)| {
						now.saturating_sub(*instant) < Duration::from_secs(10)
					})
					.collect();

				for path in matched_paths {
					let key = (path.clone(), kind_tag);

					if match entry.LastSeen.get(&key) {
						Some(previous)
							if now.saturating_sub(*previous)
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
						Common::FileSystem::Watcher::Event::WatcherEventRow {
							Handle: handle_for_callback.clone(),
							Kind: kind,
							Path: path,
						},
					);
				}
			},
		)
		.map_err(|error| {
			Error_Common::ErrorCommon::Unknown {
				Description: format!("FileWatcher create failed: {}", error),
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
							LastSeen: BBTreeMap::new(),
							Root: Root.clone(),
							Watcher: watcher,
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
					return Err(Error_Common::ErrorCommon::Unknown {
						Description: format!(
							"FileWatcher watch failed for {}: {}",
							Root.display(),
							error
						),
					});
				}
			},
		}
	}

	/// Unregisters a watcher handle, removing an alias or the primary entry.
	async fn UnregisterWatcher(
		&self,

		Handle: String,
	) -> Result<(), Error_Common::ErrorCommon> {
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
				Hosted::Diagnostic_Log!(
					Hosted::Diagnostic::Code::MountainFileWatcherWarning,
					"[FileWatcherProvider] primary handle={} unregistered with \
					 {} aliases; disposing aliases",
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
			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainFileWatcherWarning,
				"[FileWatcherProvider] UnregisterWatcher: unknown handle={}",
				Handle
			);
		}

		// Clear the dedup-index entry pointing at this primary so a
		// future registration for the same triple opens a fresh OS
		// watcher rather than aliasing to a removed handle.
		if let Ok(mut Guard) = state.DedupIndex.lock() {
			let Keys: Vec<DedupKey> = Guard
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

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::ContractWatcher as _,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;
use bbtree::unsync::BBTreeMap;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Events::{
		CompileGlobToRegex::Fn as CompileGlobToRegex,
		DeferWatcher::Fn as DeferWatcher,
		MapEventKind::Fn as MapEventKind,
	},
	State::{
		Filters::{
			EnsureFilter::Fn as EnsureFilter,
			RemoveFilter::Fn as RemoveFilter,
		},
		Forwarding::DebounceWindow::Const as DebounceWindow,
		Watchers::{
			DedupKey::WatchersDedupKey as DedupKey,
			WatcherEntry::WatchersWatcherEntry as WatcherEntry,
			WatcherState::WatchersWatcherState as WatcherState,
		},
	},
};
use crate::dev_log;
