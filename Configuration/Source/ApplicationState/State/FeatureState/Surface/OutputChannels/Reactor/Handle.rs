//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Handle: Handle

/// Bounded capacity of the output channels actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the output channels reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. The channel table is never behind a blocking
/// mutex: the actor owns it once started and readers borrow the latest
/// immutable snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the channel table.
	Snapshot: Latest<Arc<SnapshotMap>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl Handle {
	/// Creates a handle whose snapshot is an empty channel table.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `OutputChannels::default()` in synchronous tests).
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

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<SnapshotMap> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Inserts or replaces a channel row through the owning actor.
	pub async fn AddOrUpdate(
		&self,

		id: String,

		channel: OutputChannelStateDTO,
	) {
		let _ = self
			.Dispatch(|reply| Command::AddOrUpdate { id, channel, reply })
			.await;
	}

	/// Inserts a channel row only when its id is absent; reports whether the
	/// row was inserted.
	pub async fn AddIfAbsent(
		&self,

		id: String,

		channel: OutputChannelStateDTO,
	) -> bool {
		self.Dispatch(|reply| Command::AddIfAbsent { id, channel, reply })
			.await
			.unwrap_or(false)
	}

	/// Removes a channel row through the owning actor.
	pub async fn Remove(&self, id: &str) {
		let _ = self
			.Dispatch(|reply| Command::Remove { id: id.to_string(), reply })
			.await;
	}

	/// Drops every channel row through the owning actor.
	pub async fn Clear(&self) {
		let _ = self.Dispatch(|reply| Command::Clear { reply }).await;
	}

	/// Inserts a default row when absent and sets its name only when empty.
	pub async fn Register(&self, id: String, name: String) {
		let _ =
			self.Dispatch(|reply| Command::Register { id, name, reply }).await;
	}

	/// Inserts a default row when absent and retains appended text in it.
	///
	/// Empty ids and empty text are ignored, matching the RPC retention helper.
	pub async fn RecordAppend(&self, id: &str, text: &str) {
		if id.is_empty() || text.is_empty() {
			return;
		}

		let _ = self
			.Dispatch(|reply| {
				Command::RecordAppend {
					id: id.to_string(),
					text: text.to_string(),
					reply,
				}
			})
			.await;
	}

	/// Appends to an existing channel buffer with the provider's 10 MB trim.
	/// Returns `Some(())` when the channel existed, `None` otherwise.
	pub async fn AppendContent(&self, id: &str, value: &str) -> Option<()> {
		self.Dispatch(|reply| {
			Command::AppendContent {
				id: id.to_string(),
				value: value.to_string(),
				reply,
			}
		})
		.await
		.flatten()
	}

	/// Replaces an existing channel buffer. Returns `Some(())` when the
	/// channel existed, `None` otherwise.
	pub async fn ReplaceContent(&self, id: &str, value: &str) -> Option<()> {
		self.Dispatch(|reply| {
			Command::ReplaceContent {
				id: id.to_string(),
				value: value.to_string(),
				reply,
			}
		})
		.await
		.flatten()
	}

	/// Clears an existing channel buffer. Returns `Some(())` when the channel
	/// existed, `None` otherwise.
	pub async fn ClearContent(&self, id: &str) -> Option<()> {
		self.Dispatch(|reply| {
			Command::ClearContent { id: id.to_string(), reply }
		})
		.await
		.flatten()
	}

	/// Sets an existing channel's visibility flag. Returns `Some(())` when the
	/// channel existed, `None` otherwise.
	pub async fn SetVisibility(&self, id: &str, visible: bool) -> Option<()> {
		self.Dispatch(|reply| {
			Command::SetVisibility { id: id.to_string(), visible, reply }
		})
		.await
		.flatten()
	}

	/// Hides every other channel and marks the named channel visible. Returns
	/// `Some(())` when the named channel existed, `None` otherwise.
	pub async fn Reveal(&self, id: &str) -> Option<()> {
		self.Dispatch(|reply| Command::Reveal { id: id.to_string(), reply })
			.await
			.flatten()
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
				"output",
				"warn: [OutputChannels] Output channels reactor is not \
				 accepting commands; write skipped"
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
						OutputChannelsReactor::new(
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

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	OutputChannelsReactor::OutputChannelsReactor,
	Snapshot::ReactorSnapshotTypeType as SnapshotMap,
};
use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	dev_log,
};
