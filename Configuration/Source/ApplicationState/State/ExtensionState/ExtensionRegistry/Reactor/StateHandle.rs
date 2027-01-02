//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateHandle: StateHandle

use std::{path::PathBuf, sync::Arc};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{OnceCell, oneshot};

use super::{
	RegistrySnapshot::RegistrySnapshot,
	StateCommand::StateCommand,
	StateReactor::StateReactor,
};

/// Bounded capacity of the registry state actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the extension registry's state reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// State itself is never behind a blocking mutex: the actor owns the scan
/// paths, enabled proposed APIs and provider-handle counter once started, and
/// readers borrow the latest immutable `Arc<RegistrySnapshot>` snapshot.
#[derive(Clone)]
pub struct StateHandle {
	/// Latest immutable snapshot of the actor-owned read state.
	Snapshot: Latest<Arc<RegistrySnapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<StateCommand>>>,
}

impl StateHandle {
	/// Creates a handle whose snapshot has empty scan paths and no enabled
	/// proposed APIs.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from
	/// `ExtensionRegistry::ExtensionStateExtensionRegistryRow::default()` in
	/// synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(RegistrySnapshot::default())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable registry snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&RegistrySnapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &RegistrySnapshot = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<RegistrySnapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Replaces the extension scan-path vector through the owning actor and
	/// awaits the reply sent after the new snapshot is published.
	pub async fn SetExtensionScanPaths(&self, paths: Vec<PathBuf>) {
		let _ = self
			.Send(|reply| StateCommand::SetExtensionScanPaths { paths, reply })
			.await;
	}

	/// Appends one extension scan path through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn AddExtensionScanPath(&self, path: PathBuf) {
		let _ = self
			.Send(|reply| StateCommand::AddExtensionScanPath { path, reply })
			.await;
	}

	/// Appends one proposed API name to an extension's enabled list through the
	/// owning actor and awaits the reply sent after the new snapshot is
	/// published.
	pub async fn EnableProposedAPI(
		&self,

		extension_id: String,

		api_name: String,
	) {
		let _ = self
			.Send(|reply| {
				StateCommand::EnableProposedAPI {
					extension_id,
					api_name,
					reply,
				}
			})
			.await;
	}

	/// Replaces the enabled proposed-API map through the owning actor and
	/// awaits the reply sent after the new snapshot is published.
	pub async fn SetEnabledProposedAPIs(
		&self,

		apis: BBTreeMap<String, Vec<String>>,
	) {
		let _ = self
			.Send(|reply| StateCommand::SetEnabledProposedAPIs { apis, reply })
			.await;
	}

	/// Allocates the next provider handle through the owning actor and awaits
	/// the pre-increment value.
	///
	/// Returns `0` only when the actor is no longer accepting commands (for
	/// example during shutdown); the failure is logged.
	pub async fn NextProviderHandle(&self) -> u32 {
		self.Send(|reply| StateCommand::NextProviderHandle { reply })
			.await
			.unwrap_or(0)
	}

	/// Resets the provider-handle counter to `1` through the owning actor and
	/// awaits the reply.
	pub async fn ResetProviderHandle(&self) {
		let _ = self
			.Send(|reply| StateCommand::ResetProviderHandle { reply })
			.await;
	}

	/// Returns the state actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<StateCommand> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						StateReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Returns `None` when the actor is closed or drops the
	/// reply.
	async fn Send<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> StateCommand,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [ExtensionRegistry] Registry state reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}
}

use bbtree::unsync::BBTreeMap;

use crate::dev_log;