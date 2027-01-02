//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState::Get: obtain (or create) the global WatcherState

impl WatcherState {
	/// Obtain (or create) the global WatcherState. The forwarder task is
	/// spawned on first access. Must be called from within a tokio runtime.
	pub fn Get(env: &MountainEnvironment) -> Arc<WatcherState> {
		// One WatcherState per process - the backing notify watchers are
		// cheap and multiplex fine, and we want a single forwarder task.
		static Global: OnceLock<Arc<WatcherState>> = OnceLock::new();

		use std::sync::OnceLock;

		Global
			.get_or_init(|| {
				// Bounded: a burst (git checkout, build output) drops excess
				// events instead of growing the queue without bound.
				let (tx, mut rx) = TokioMPSC::channel::<
					Common::FileSystem::Watcher::Event::WatcherEventRow,
				>(4096);

				let state = Arc::new(WatcherState {
					Aliases: Arc::new(Mutex::new(BBTreeMap::new())),
					Clock: Hosted::Time::System_Clock::System_Clock::New(),
					DedupIndex: Arc::new(Mutex::new(BBTreeMap::new())),
					Deferred: Arc::new(Mutex::new(BBTreeMap::new())),
					Entries: Arc::new(Mutex::new(BBTreeMap::new())),
					EventSender: tx,
					Filters: Arc::new(Mutex::new(BBTreeMap::new())),
					HandleToPrimary: Arc::new(Mutex::new(BBTreeMap::new())),
				});

				// The forwarder task holds a clone of the environment; state
				// is captured by Arc clone for the alias fan-out lookup.
				let env_clone = env.clone();

				let state_clone = state.clone();

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						use tauri::Emitter;

						while let Some(
						Common::FileSystem::Watcher::Event::WatcherEventRow {
							Handle,
							Kind,
							Path,
						},
					) = rx.recv().await
					{
						let ipc_provider:Arc<dyn IPC::Provider::IPCProviderTrait> =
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
									Hosted::Diagnostic_Log!(
										Hosted::Diagnostic::Code::MountainFileWatcherWarning,

										"[FileWatcherProvider] dropping event for \
										 unknown handle={} kind={} path={:?}",
										Handle,

										Kind.AsString(),

										Path
									);

									continue;
								},
							};

						if !PathWithinRoot(&Root, &Path) {
							Hosted::Diagnostic_Log!(
								Hosted::Diagnostic::Code::MountainFileWatcherWarning,

								"[FileWatcherProvider] dropping event outside \
								 watcher root handle={} root={} path={:?}",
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

						if let Some(AliasList) = state_clone
							.Aliases
							.lock()
							.ok()
							.and_then(|Guard| Guard.get(&Handle).cloned())

						{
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
								Hosted::Diagnostic_Log!(
									Hosted::Diagnostic::Code::MountainFileWatcherWarning,

									"[FileWatcherProvider] dropping event for \
									 unknown recipient handle={}",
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
									Hosted::Diagnostic_Log!(
										Hosted::Diagnostic::Code::MountainFileWatcherWarning,

										"[FileWatcherProvider] \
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
										Hosted::Diagnostic_Log!(
											Hosted::Diagnostic::Code::MountainFileWatcherWarning,

											"[FileWatcherProvider] Failed to \
											 forward event handle={} kind={} \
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
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");

				state
			})
			.clone()
	}
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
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

use super::{
	super::{
		super::{
			super::{
				super::super::MountainEnvironment::MountainEnvironment,
				Events::{
					CocoonFileEventPayload::Fn as CocoonFileEventPayload,
					PathWithinRoot::Fn as PathWithinRoot,
				},
			},
			Filters::FilterOf::Fn as FilterOf,
			Forwarding::SessionOfHandle::Fn as SessionOfHandle,
		},
		WatcherHandleKnown::Fn as WatcherHandleKnown,
	},
	WatchersWatcherState as WatcherState,
};
use crate::dev_log;
