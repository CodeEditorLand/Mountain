//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Handle: Handle

/// Bounded capacity of the performance-stats reactor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the performance-stats reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The aggregate itself is never behind a blocking mutex: the actor owns it
/// once started and readers borrow the latest immutable
/// `Arc<PerformanceStats>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the performance-stats aggregate.
	Snapshot: Latest<Arc<PerformanceStats>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first ticks initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is the zeroed performance stats.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `WindAdvancedSync::new`). The actor starts lazily on
	/// the first tick.
	pub fn new() -> Self {
		Self::WithState(PerformanceStats {
			average_processing_time_ms: 0.0,

			connection_uptime: 0,

			error_count: 0,

			last_update: 0,

			peak_message_rate: 0,

			total_messages_received: 0,

			total_messages_sent: 0,
		})
	}

	/// Creates a handle whose snapshot is `Initial`.
	///
	/// Does not spawn a task; the actor starts lazily on the first tick.
	pub(crate) fn WithState(Initial: PerformanceStats) -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Initial)),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the aggregate is not cloned; the closure borrows
	/// the snapshot directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&PerformanceStats) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &PerformanceStats = &**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest snapshot.
	pub fn Snapshot(&self) -> Arc<PerformanceStats> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs one performance tick through the owning actor and returns the
	/// serialized stats payload, or `None` when serialization fails or the
	/// actor is no longer accepting commands.
	pub(crate) async fn Tick(&self) -> Option<Value> {
		self.Request::<Option<Value>>(|reply| Command::Tick { reply })
			.await
			.unwrap_or(None)
	}

	/// Sends one typed command to the already-started (or starting) actor and
	/// awaits its typed reply. Returns `None` when the actor is no longer
	/// accepting commands.
	async fn Request<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> Command,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"ipc",
				"warn: [WindAdvancedSync] Performance stats reactor is not \
				 accepting commands; tick skipped"
			);

			return None;
		}

		Applied.await.ok()
	}

	/// Returns the performance-stats actor handle, starting the actor on first
	/// use.
	async fn Actor(&self) -> &ReactorHandle<Command> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						PerformanceStatsReactor::new(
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
use serde_json::Value;
use tokio::sync::{OnceCell, oneshot};

use super::{
	Command::Command,
	PerformanceStatsReactor::PerformanceStatsReactor,
};
use crate::{
	IPC::AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	dev_log,
};
