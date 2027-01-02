//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Handle: Handle

/// Bounded capacity of the test-provider actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the test-provider reactor.
///
/// Clones share the latest-value snapshot, the lazily started actor handle and
/// the async write-ordering gate. Test-provider state is never behind a
/// blocking mutex: the actor owns it once started and readers borrow the latest
/// immutable `Arc<Snapshot>`.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the test-provider state.
	Snapshot: Latest<Arc<Snapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<Command>>>,

	/// Async gate that orders write commands issued through this handle (and
	/// its clones). Never taken by readers.
	WriteGate: Arc<AsyncMutex<()>>,
}

impl fmt::Debug for Handle {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter
			.debug_struct("TestProviderStateHandle")
			.finish_non_exhaustive()
	}
}

impl Handle {
	/// Creates a handle whose snapshot is empty test-provider state.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `TestProviderState::default()` in synchronous tests).
	/// The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(Snapshot {
				Controllers: BBTreeMap::new(),
				ActiveRuns: BBTreeMap::new(),
			})),

			Actor: Arc::new(OnceCell::new()),

			WriteGate: Arc::new(AsyncMutex::new(())),
		}
	}

	/// Runs `Access` with the latest immutable snapshot.
	///
	/// No mutex is taken and the state is not cloned; the closure borrows the
	/// snapshot directly for its duration.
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

	/// Returns the registered controller for `ControllerID`, if present.
	pub fn Controller(
		&self,

		ControllerID: &str,
	) -> Option<TestControllerState::TestProviderTestControllerState> {
		self.Snapshot.borrow().Controllers.get(ControllerID).cloned()
	}

	/// Whether `ControllerID` is present in the controller registry.
	pub fn ContainsController(&self, ControllerID: &str) -> bool {
		self.Snapshot.borrow().Controllers.contains_key(ControllerID)
	}

	/// Returns a cloned map of every registered controller.
	pub fn Controllers(
		&self,
	) -> BBTreeMap<String, TestControllerState::TestProviderTestControllerState>
	{
		self.Snapshot.borrow().Controllers.clone().into_iter().collect()
	}

	/// Returns the active run for `RunIdentifier`, if present.
	pub fn Run(
		&self,

		RunIdentifier: &str,
	) -> Option<TestRun::TestProviderTestRun> {
		self.Snapshot.borrow().ActiveRuns.get(RunIdentifier).cloned()
	}

	/// Returns a cloned map of every active run.
	pub fn ActiveRuns(
		&self,
	) -> BBTreeMap<String, TestRun::TestProviderTestRun> {
		self.Snapshot.borrow().ActiveRuns.clone().into_iter().collect()
	}

	/// Inserts or replaces a test controller through the owning actor.
	pub async fn InsertController(
		&self,

		ControllerID: String,

		Controller: TestControllerState::TestProviderTestControllerState,
	) {
		let _ = self
			.Dispatch(|reply| {
				Command::InsertController { ControllerID, Controller, reply }
			})
			.await;
	}

	/// Removes a test controller by identifier through the owning actor.
	pub async fn RemoveController(&self, ControllerID: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveController {
					ControllerID: ControllerID.to_string(),
					reply,
				}
			})
			.await;
	}

	/// Removes a test controller and every active run owned by it through the
	/// owning actor.
	pub async fn UnregisterController(&self, ControllerID: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::UnregisterController {
					ControllerID: ControllerID.to_string(),
					reply,
				}
			})
			.await;
	}

	/// Inserts or replaces an active test run through the owning actor.
	pub async fn InsertRun(
		&self,

		RunIdentifier: String,

		Run: TestRun::TestProviderTestRun,
	) {
		let _ = self
			.Dispatch(|reply| Command::InsertRun { RunIdentifier, Run, reply })
			.await;
	}

	/// Removes an active test run by identifier through the owning actor.
	pub async fn RemoveRun(&self, RunIdentifier: &str) {
		let _ = self
			.Dispatch(|reply| {
				Command::RemoveRun {
					RunIdentifier: RunIdentifier.to_string(),
					reply,
				}
			})
			.await;
	}

	/// Sets the status of an existing active run through the owning actor.
	///
	/// Returns `true` when the run existed and was updated, `false` when the
	/// run identifier is unknown (or the actor is not accepting commands).
	pub async fn UpdateRunStatus(
		&self,

		RunIdentifier: &str,

		Status: TestRunStatus::TestProviderTestRunStatusEnumType,
	) -> bool {
		self.Dispatch(|reply| {
			Command::UpdateRunStatus {
				RunIdentifier: RunIdentifier.to_string(),
				Status,
				reply,
			}
		})
		.await
		.unwrap_or(false)
	}

	/// Inserts per-test results into an existing active run through the owning
	/// actor.
	///
	/// Returns `true` when the run existed and results were stored, `false`
	/// when the run identifier is unknown (or the actor is not accepting
	/// commands).
	pub async fn StoreTestResults(
		&self,

		RunIdentifier: &str,

		Results: Vec<TestResult::TestProviderTestResultRowType>,
	) -> bool {
		self.Dispatch(|reply| {
			Command::StoreTestResults {
				RunIdentifier: RunIdentifier.to_string(),
				Results,
				reply,
			}
		})
		.await
		.unwrap_or(false)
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

		self.SendOrdered(Build).await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Callers hold the write-ordering gate.
	async fn SendOrdered<R>(
		&self,

		Build: impl FnOnce(oneshot::Sender<R>) -> Command,
	) -> Option<R>
	where
		R: Send + 'static, {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [TestProviderState] Test-provider reactor is not \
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
						TestProviderReactor::new(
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

use std::{fmt, sync::Arc};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeMap;
use tokio::sync::{Mutex as AsyncMutex, OnceCell, oneshot};

use super::{
	Command::Command,
	Snapshot::Snapshot,
	TestProviderReactor::TestProviderReactor,
};
use crate::{
	Environment::TestProvider::{
		TestControllerState,
		TestResult,
		TestRun,
		TestRunStatus,
	},
	dev_log,
};
