//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Handle: Handle

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};
use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use super::{
	Command::Command,
	DiagnosticsReactor::DiagnosticsReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};

/// Bounded capacity of the diagnostics actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the diagnostics reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The diagnostics map is never behind a
/// blocking mutex: the actor owns the map once started and readers borrow the
/// latest immutable `Arc<Snapshot::ReactorSnapshotTypeType>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the diagnostics map.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty diagnostics map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DiagnosticsState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(SnapshotMap::new())),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the map is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&SnapshotMap) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &SnapshotMap = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<SnapshotMap> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Replaces every resource entry for `owner` through the owning actor.
	pub async fn SetByOwner(
		&self,

		owner: String,

		diagnostics: BBTreeMap<String, Vec<MarkerDataDTO>>,
	) {
		let _ = self
			.Dispatch(|reply| Command::SetByOwner { owner, diagnostics, reply })
			.await;
	}

	/// Replaces one resource's marker list for `owner` through the owning
	/// actor, creating the owner when absent.
	pub async fn SetByOwnerAndResource(
		&self,

		owner: String,

		resource: String,

		markers: Vec<MarkerDataDTO>,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::SetByOwnerAndResource {
					owner,
					resource,
					markers,
					reply,
				}
			})
			.await;
	}

	/// Removes every resource entry for `owner` and returns the removed
	/// resource keys, or `None` when the owner was absent.
	pub async fn ClearByOwner(&self, owner: &str) -> Option<Vec<String>> {
		self.Dispatch(|reply| {
			Command::ClearByOwner { owner: owner.to_string(), reply }
		})
		.await
		.flatten()
	}

	/// Removes one resource's marker list for `owner` and reports whether an
	/// entry was removed.
	pub async fn ClearByOwnerAndResource(
		&self,

		owner: &str,

		resource: &str,
	) -> bool {
		self.Dispatch(|reply| {
			Command::ClearByOwnerAndResource {
				owner: owner.to_string(),
				resource: resource.to_string(),
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Removes every owner and resource entry through the owning actor.
	pub async fn ClearAll(&self) {
		let _ = self.Dispatch(|reply| Command::ClearAll { reply }).await;
	}

	/// Serializes one write through the ordering gate, sends the command built
	/// from `Build` to the actor, and waits for its reply.
	///
	/// Returns `None` when the actor is not accepting commands (closed) or the
	/// reply channel was dropped.
	async fn Dispatch<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let _Gate = self.WriteGate.lock().await;

		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [DiagnosticsState] Diagnostics reactor is not accepting \
				 commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						DiagnosticsReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use bbtree::unsync::BBTreeMap;

use crate::dev_log;