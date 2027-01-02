//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Handle: Handle

use std::{
	borrow::Borrow,
	ops::{ControlFlow, RangeBounds},
	sync::Arc,
};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;

use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Reactor::ExternalURIOpenersReactor,
	Snapshot::Snapshot,
};

use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration as ExternalURIOpenerRegistration;

/// Bounded capacity of the opener mirror actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the legacy external URI opener mirror reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The map is never behind a blocking mutex: the
/// actor owns it once started and readers borrow the latest immutable
/// snapshot.
///
/// Reads mirror `BBTreeMap`'s read surface (`read`, `scan`, `contains_key`,
/// `len`, `is_empty`) with the same closure and ordering semantics, so
/// read-only callers such as the native host's opener candidates keep their
/// synchronous code. `Read` and `Snapshot` expose the whole snapshot map
/// directly.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the opener mirror.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty opener mirror.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `FeatureState::State::FeatureStateStateRow::default()`
	/// in synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot {
				ExternalURIOpeners: Default::default(),
			})),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	pub fn Read<R>(&self, Access: impl FnOnce(&Snapshot) -> R) -> R {
		let Current = self.Snapshot.borrow();

		Access({
			let Eliminated: &Snapshot = &**Current;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest immutable snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs `f` on the opener registration stored under `key` and returns what
	/// `f` returned; `None` without one. Mirrors `BBTreeMap::read`.
	pub fn read<Q, R>(
		&self,

		key: &Q,

		f: impl FnOnce(&String, &ExternalURIOpenerRegistration) -> R,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			Map.ExternalURIOpeners
				.get_key_value(key)
				.map(|(Stored, Registration)| f(Stored, Registration))
		})
	}

	/// Runs `f` on every opener registration whose scheme lies in `range`, in
	/// ascending scheme order, until `f` breaks; returns what `f` broke with,
	/// or `None` if it never did. Mirrors `BBTreeMap::scan`.
	pub fn scan<Q, R>(
		&self,

		range: impl RangeBounds<Q>,

		mut f: impl FnMut(&String, &ExternalURIOpenerRegistration) -> ControlFlow<R>,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			for (Scheme, Registration) in
				Map.ExternalURIOpeners.range::<Q, _>(range)
			{
				if let ControlFlow::Break(Value) = f(Scheme, Registration) {
					return Some(Value);
				}
			}

			None
		})
	}

	/// Whether the mirror holds an opener registration under `key`. Mirrors
	/// `BBTreeMap::contains_key`.
	pub fn contains_key<Q>(&self, key: &Q) -> bool
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| Map.ExternalURIOpeners.contains_key(key))
	}

	/// Whether the mirror holds no opener registration.
	pub fn is_empty(&self) -> bool {
		self.Read(|Map| Map.ExternalURIOpeners.is_empty())
	}

	/// Number of scheme rows currently mirrored.
	pub fn len(&self) -> usize { self.Read(|Map| Map.ExternalURIOpeners.len()) }

	/// Inserts or replaces the opener registration for `scheme` through the
	/// owning actor.
	pub async fn Insert(
		&self,

		scheme: String,

		registration: ExternalURIOpenerRegistration,
	) {
		let _ = self
			.Dispatch(|reply| Command::Insert { scheme, registration, reply })
			.await;
	}

	/// Removes the opener registration for `scheme` through the owning actor
	/// and returns it when present.
	pub async fn Remove(
		&self,

		scheme: String,
	) -> Option<ExternalURIOpenerRegistration> {
		self.Dispatch(|reply| Command::Remove { scheme, reply }).await.flatten()
	}

	/// Removes every scheme row registered by `opener_id` through the owning
	/// actor and returns the removed schemes in ascending order.
	pub async fn RemoveByOpenerID(&self, opener_id: String) -> Vec<String> {
		self.Dispatch(|reply| Command::RemoveByOpenerID { opener_id, reply })
			.await
			.unwrap_or_default()
	}

	/// Removes every scheme row through the owning actor and returns how many
	/// were removed.
	pub async fn Clear(&self) -> usize {
		self.Dispatch(|reply| Command::Clear { reply }).await.unwrap_or(0)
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
				"url",
				"warn: [ExternalURIOpeners] opener mirror reactor is not \
				 accepting commands; write skipped"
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
						ExternalURIOpenersReactor::new(
							Initial,
							self.Snapshot.clone(),
						),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use crate::dev_log;