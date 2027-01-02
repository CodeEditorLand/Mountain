//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Handle: Handle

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
	ProviderRegistrationReactor::ProviderRegistrationReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};

/// Bounded capacity of the provider registration actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the language provider registration reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The provider table is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable snapshot.
///
/// Reads mirror `BBTreeMap`'s read surface (`read`, `scan`, `range_cloned`,
/// `contains_key`, `is_empty`) with the same closure and ordering semantics, so
/// existing read-only callers keep their synchronous code. `Read` and
/// `Snapshot` expose the whole snapshot map directly.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the provider table.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty provider table.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from
	/// `ProviderRegistration::ExtensionStateProviderRegistrationRow::default()`
	/// in synchronous tests). The actor starts lazily on the first async write.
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

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<SnapshotMap> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs `f` on the provider stored under `key` and returns what `f`
	/// returned; `None` without one. Mirrors `BBTreeMap::read`.
	pub fn read<Q, R>(
		&self,

		key: &Q,

		f: impl FnOnce(&u64, &ProviderRegistrationDTO) -> R,
	) -> Option<R>
	where
		u64: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			Map.get_key_value(key)
				.map(|(Stored, Provider)| f(Stored, &**Provider))
		})
	}

	/// Runs `f` on every provider whose handle lies in `range`, in ascending
	/// handle order, until `f` breaks; returns what `f` broke with, or `None`
	/// if it never did. Mirrors `BBTreeMap::scan`.
	pub fn scan<Q, R>(
		&self,

		range: impl RangeBounds<Q>,

		mut f: impl FnMut(&u64, &ProviderRegistrationDTO) -> ControlFlow<R>,
	) -> Option<R>
	where
		u64: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| {
			for (Handle, Provider) in Map.range::<Q, _>(range) {
				if let ControlFlow::Break(Value) = f(Handle, &**Provider) {
					return Some(Value);
				}
			}

			None
		})
	}

	/// Returns clones of the providers whose handles lie in `range`, in
	/// ascending handle order. Mirrors `BBTreeMap::range_cloned` item type and
	/// ordering, collected from one immutable snapshot.
	pub fn range_cloned<Q, R>(
		&self,

		range: R,
	) -> std::vec::IntoIter<(u64, ProviderRegistrationDTO)>
	where
		u64: Borrow<Q> + Clone,
		Q: Ord + ?Sized,
		R: RangeBounds<Q>, {
		self.Read(|Map| {
			Map.range::<Q, R>(range)
				.map(|(Handle, Provider)| (*Handle, (**Provider).clone()))
				.collect::<Vec<_>>()
		})
		.into_iter()
	}

	/// Whether the table holds a provider under `key`. Mirrors
	/// `BBTreeMap::contains_key`.
	pub fn contains_key<Q>(&self, key: &Q) -> bool
	where
		u64: Borrow<Q>,
		Q: Ord + ?Sized, {
		self.Read(|Map| Map.contains_key(key))
	}

	/// Whether the table holds no provider.
	pub fn is_empty(&self) -> bool { self.Read(|Map| Map.is_empty()) }

	/// Number of providers currently registered.
	pub fn len(&self) -> usize { self.Read(|Map| Map.len()) }

	/// Inserts or replaces a provider through the owning actor and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn RegisterProvider(
		&self,

		handle: u32,

		provider: ProviderRegistrationDTO,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::RegisterProvider { handle, provider, reply }
			})
			.await;
	}

	/// Removes a provider through the owning actor and awaits the reply that
	/// reports whether a provider existed under `handle`.
	pub async fn UnregisterProvider(&self, handle: u32) -> bool {
		self.Dispatch(|reply| Command::UnregisterProvider { handle, reply })
			.await
			.unwrap_or(false)
	}

	/// Removes every provider through the owning actor and awaits the reply
	/// reporting how many providers were removed.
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
				"extensions",
				"warn: [ProviderRegistration] Provider registration reactor \
				 is not accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the aggregate's actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						ProviderRegistrationReactor::new(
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

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	dev_log,
};