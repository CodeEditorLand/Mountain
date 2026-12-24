//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState::Get: leaf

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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

use super::Struct as WatcherState;
use super::super::super::Filters::FilterOf::Fn as FilterOf;
use super::super::WatcherHandleKnown::Fn as WatcherHandleKnown;
use super::super::super::Forwarding::SessionOfHandle::Fn as SessionOfHandle;
use super::super::super::super::Events::PathWithinRoot::Fn as PathWithinRoot;
use super::super::super::super::Events::CocoonFileEventPayload::Fn as CocoonFileEventPayload;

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
						let Root =
							match state_clone.Entries.lock().ok().and_then(
								|Guard| {
									Guard
										.get(&Handle)
										.map(|Entry| Entry.Root.clone())
								},
							) {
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
							if !WatcherHandleKnown(
								&state_clone,
								&RecipientHandle,
							) {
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
							if crate::IPC::WindServiceHandlers::Native::Watcher::Verbose::Fn(
							) {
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
