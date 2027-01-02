//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime: runtime handle and caller commands
//!
//! ## Contract
//!
//! - `Runtime::New(Configuration)` spawns one `InstallProactor` through
//!   `Reactor::Actor::spawn_proactor` on the current Tokio runtime, binds an
//!   `Operations<Reply, Failure>` handle to the actor's bounded completion
//!   mailbox with `max_in_flight + commit_capacity` permits plus
//!   `completion_capacity + 64` mailbox/batch headroom for settled tasks,
//!   stores that handle in the shared state and returns the cloneable runtime
//!   handle.
//! - `Runtime::Shared()` builds the process-wide runtime once behind
//!   `OnceLock`, entered on the dedicated shared Tokio runtime
//!   (`Shared::Get()`), configured from `Configuration::From_Env()`.
//! - `Runtime::Enabled()` reads the runtime activation gate
//!   `LAND_EXTENSION_INSTALL_PROACTOR` (`1`/`true`/`on`/`yes`, trimmed and
//!   case-insensitive); every other value or an unset variable keeps the legacy
//!   direct handlers.
//! - `Submit(work)` is the synchronous admission command: it refuses with
//!   `Outcome::Gap` when closed, attaches a duplicate caller to an active or
//!   queued flight for the same logical key (single-flight, bounded by
//!   `max_waiters`), admits a new flight immediately when a prepare permit is
//!   free and the queue is empty, otherwise appends it to the bounded FIFO
//!   queue or refuses with `Gap::Overloaded` when the queue is full. It never
//!   awaits and requires a Tokio runtime context only on the admission path
//!   that calls `Operations::try_submit_with`.
//! - `Cancel(key)` is the cancellation command: a queued flight is removed and
//!   settled `Cancelled` immediately; a preparing flight gets the flight's
//!   cancellation scope cancelled before `Operations::cancel` is awaited (so a
//!   prepare that already settled is discarded by the actor and can never
//!   commit); a committing flight is reported as `Commit_In_Progress` and is
//!   left to finish; an unknown key is `Not_Found`.
//! - `Cancel_All()` cancels every queued and preparing flight and leaves
//!   commits running, returning the typed `CancelReport`; `Shutdown()` marks
//!   the runtime closed and then cancels everything cancellable.
//! - `Snapshot()`, `Subscribe()`, `Metrics()`, `Ledger()`, `Completions()`,
//!   `In_Flight()`, `Max_In_Flight()`, `Configuration()` and `Is_Closed()` are
//!   the read-only observation surface; readers never take the coordinator lock
//!   for `Snapshot`/`Subscribe`.
//!
//! ## Limits
//!
//! - `Submit` and `Cancel`/`Cancel_All`/`Shutdown` require a Tokio runtime
//!   context for their admission/cancel await paths; `Shared()` can be built
//!   from anywhere because it enters the dedicated shared runtime itself.
//! - `Submit`'s `Operations` admission is attempted while the coordinator lock
//!   is held; `try_submit_with` never awaits, so this cannot block on mailbox
//!   capacity.
//! - `Cancel_All` counts a preparing flight that was already cancelling in
//!   `preparing` but does not issue a second `Operations::cancel`.
//! - `Metrics` combines relaxed `Operations` counters with lock-protected owner
//!   counters and is not a transactional snapshot across both.
//! - The actor lives on the dedicated shared runtime (`Shared::Get()`), while
//!   prepare/commit operation tasks are spawned by `try_submit_with` on the
//!   Tokio runtime current at admission (the IPC caller's runtime in
//!   production, the shared runtime in tests); the submitting runtime must
//!   therefore outlive the admitted work.

/// Outcome of one `Runtime::Cancel` command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelOutcome {
	/// A queued flight was removed, or a preparing flight was marked
	/// cancelling and `Operations::cancel` was issued.
	Cancelled,

	/// The flight was already in its non-cancellable commit stage; the commit
	/// runs to completion and will still deliver its envelope or error.
	Commit_In_Progress,

	/// The preparing flight was already marked cancelling; the in-flight
	/// `Cancelled` completion will settle it.
	Already_Cancelling,

	/// No active or queued flight exists for that logical key.
	Not_Found,
}

/// Typed result of `Runtime::Cancel_All` / `Runtime::Shutdown`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CancelReport {
	/// Queued flights removed and settled `Cancelled`.
	pub queued: usize,

	/// Preparing flights marked cancelling (including ones already
	/// cancelling).
	pub preparing: usize,

	/// Committing flights left running because their commit already started.
	pub commits_left_running: usize,
}

/// Cloneable handle to the process-wide or a test-owned install/download
/// proactor.
pub struct Runtime {
	/// Operation runtime bound to the actor's completion mailbox.
	operations: Operations<Reply, Failure>,

	/// Shared coordinator, snapshot cell and completion broadcast.
	shared: Arc<Shared_State>,

	/// Sanitized configuration this runtime was built with.
	config: Configuration,
}

impl Runtime {
	/// Build a runtime on the current Tokio runtime context.
	pub fn New(config: Configuration) -> Self {
		let config = config.Sanitized();

		let (completions, _) = broadcast::channel(config.completion_capacity);

		let shared = Arc::new(Shared_State {
			config: config.clone(),

			coordinator: std::sync::Mutex::new(Coordinator::New(&config)),

			latest: Reactor::Latest::Latest::new(Arc::new(Snapshot::default())),

			completions,

			operations: OnceLock::new(),
		});

		let sink = shared.completions.clone();

		let (handle, _task) = spawn_proactor(
			InstallProactor { shared: shared.clone() },
			config.completion_capacity,
			move |event: CompletionEvent| {
				let _ = sink.send(event);
			},
		);

		// The coordinator enforces the real concurrency classes
		// (`max_in_flight` prepares and `commit_capacity` commits). The
		// operation permit pool adds mailbox/batch headroom because a settled
		// task can still hold its permit while its completion waits for
		// mailbox capacity or until the actor has removed it from the
		// coordinator; that headroom can never admit extra work because the
		// coordinator admits prepares and commits only inside their class
		// bounds.
		let permits = config
			.max_in_flight
			.saturating_add(config.commit_capacity)
			.saturating_add(config.completion_capacity)
			.saturating_add(64);

		let operations = Operations::new(handle, permits);

		let _ = shared.operations.set(operations.clone());

		Self { operations, shared, config }
	}

	/// The process-wide runtime on the dedicated shared Tokio runtime.
	pub fn Shared() -> &'static Self {
		static SHARED: OnceLock<Runtime> = OnceLock::new();

		SHARED.get_or_init(|| {
			let _guard = Shared::Get().enter();

			Self::New(Configuration::From_Env())
		})
	}

	/// Whether the runtime activation gate is enabled. Unset or any value
	/// other than `1`, `true`, `on` or `yes` keeps the legacy direct handlers.
	pub fn Enabled() -> bool {
		Hosted::Environment::Read::String("LAND_EXTENSION_INSTALL_PROACTOR")
			.map(|value| {
				matches!(
					value.trim().to_ascii_lowercase().as_str(),
					"1" | "true" | "on" | "yes"
				)
			})
			.unwrap_or(false)
	}

	/// Admit one flight or attach the caller to an existing flight with the
	/// same logical key. Returns the caller's ticket or a pre-admission gap.
	pub(crate) fn Submit(&self, work: Work) -> Result<Ticket, Outcome> {
		let flight_key = work.key.clone();

		let (sender, receiver) = oneshot::channel();

		let mut coordinator = Lock(&self.shared);

		if coordinator.closed {
			coordinator.counters.rejected_closed +=
				Common::Notice::ContainerCount::One();

			coordinator.Publish(&self.shared.latest);

			return Err(Outcome::Gap(InstallGap::Closed));
		}

		let max_waiters = self.config.max_waiters;

		// Single-flight: attach to an active flight for the same logical key.
		if coordinator.active.contains_key(&flight_key) {
			let full = coordinator
				.active
				.get(&flight_key)
				.map(|flight| flight.waiters.len() >= max_waiters)
				.unwrap_or(false);

			if full {
				coordinator.counters.rejected_waiters +=
					Common::Notice::ContainerCount::One();

				coordinator.Publish(&self.shared.latest);

				return Err(Outcome::Gap(InstallGap::WaiterLimit {
					max_waiters,
				}));
			}

			let attached_request = {
				let Some(flight) = coordinator.active.get_mut(&flight_key)
				else {
					return Err(Outcome::Gap(InstallGap::Closed));
				};

				flight.waiters.push(sender);

				flight.coalesced += 1;

				flight.request
			};

			coordinator.counters.coalesced +=
				Common::Notice::ContainerCount::One();

			coordinator.Publish(&self.shared.latest);

			return Ok(Ticket::New(
				flight_key,
				attached_request,
				receiver,
				true,
			));
		}

		// Single-flight: attach to a queued flight for the same logical key.
		if let Some(index) =
			coordinator.queue.iter().position(|flight| flight.key == flight_key)
		{
			let full = coordinator
				.queue
				.get(index)
				.map(|flight| flight.waiters.len() >= max_waiters)
				.unwrap_or(false);

			if full {
				coordinator.counters.rejected_waiters +=
					Common::Notice::ContainerCount::One();

				coordinator.Publish(&self.shared.latest);

				return Err(Outcome::Gap(InstallGap::WaiterLimit {
					max_waiters,
				}));
			}

			if let Some(flight) = coordinator.queue.get_mut(index) {
				flight.waiters.push(sender);

				flight.coalesced += 1;
			}

			coordinator.counters.coalesced +=
				Common::Notice::ContainerCount::One();

			coordinator.Publish(&self.shared.latest);

			return Ok(Ticket::New(flight_key, None, receiver, true));
		}

		// New flight.
		let has_capacity = coordinator.queue.is_empty()
			&& coordinator.active_prepares < self.config.max_in_flight;

		if has_capacity {
			return match coordinator.Admit_New(
				Flight::New(work, sender),
				&self.operations,
				&self.config,
			) {
				Ok(request_key) => {
					coordinator.Publish(&self.shared.latest);

					Ok(Ticket::New(
						flight_key,
						Some(request_key),
						receiver,
						false,
					))
				},

				Err(outcome) => {
					coordinator.counters.rejected_admission +=
						Common::Notice::ContainerCount::One();

					coordinator.Publish(&self.shared.latest);

					Err(outcome)
				},
			};
		}

		if coordinator.queue.len() >= self.config.max_queue {
			coordinator.counters.rejected_queue_full +=
				Common::Notice::ContainerCount::One();

			coordinator.Publish(&self.shared.latest);

			return Err(Outcome::Gap(InstallGap::Overloaded {
				max_in_flight: self.config.max_in_flight,

				max_queue: self.config.max_queue,
			}));
		}

		let mut flight = Flight::New(work, sender);

		flight.stage = Stage::Queued;

		coordinator.queue.push_back(flight);

		coordinator.counters.submitted += Common::Notice::ContainerCount::One();

		coordinator.counters.queued += Common::Notice::ContainerCount::One();

		coordinator.Publish(&self.shared.latest);

		Ok(Ticket::New(flight_key, None, receiver, false))
	}

	/// Cancel one logical flight. See `CancelOutcome` for the typed result.
	pub async fn Cancel(&self, flight: &FlightKey) -> CancelOutcome {
		let mut cancel_request: Option<RequestKey> = None;

		let mut queued: Option<(Flight, CompletionEvent)> = None;

		let outcome = {
			let mut coordinator = Lock(&self.shared);

			let active_state = coordinator.active.get(flight).map(|entry| {
				(entry.stage, entry.Cancelled.Is_Cancelled(), entry.request)
			});

			match active_state {
				Some((Stage::Committing, ..)) => {
					coordinator.counters.deferred_cancels +=
						Common::Notice::ContainerCount::One();

					coordinator.Publish(&self.shared.latest);

					CancelOutcome::Commit_In_Progress
				},

				Some((Stage::Preparing, true, _)) => {
					CancelOutcome::Already_Cancelling
				},

				Some((Stage::Preparing, false, request)) => {
					if let Some(entry) = coordinator.active.get_mut(flight) {
						let _ = entry.Cancelled.Cancel();
					}

					cancel_request = request;

					coordinator.Publish(&self.shared.latest);

					CancelOutcome::Cancelled
				},

				_ => {
					match coordinator.Cancel_Queued(flight, &self.shared.latest)
					{
						Some(found) => {
							queued = Some(found);

							CancelOutcome::Cancelled
						},

						None => CancelOutcome::Not_Found,
					}
				},
			}
		};

		if let Some((entry, event)) = queued {
			for waiter in entry.waiters {
				let _ = waiter.send(Outcome::Cancelled);
			}

			let _ = self.shared.completions.send(event);

			return outcome;
		}

		if let Some(request_key) = cancel_request {
			// If the prepare already settled, this returns false; its
			// completion is already queued and the actor observes
			// the cancellation scope and discards it instead of committing.
			let _ = self.operations.cancel(request_key).await;
		}

		outcome
	}

	/// Cancel every queued and preparing flight; commits already running are
	/// left to finish.
	pub async fn Cancel_All(&self) -> CancelReport {
		let mut requests: Vec<RequestKey> = Vec::new();

		let mut report = CancelReport::default();

		let queued: Vec<(Flight, CompletionEvent)> = {
			let mut coordinator = Lock(&self.shared);

			let queued = coordinator.Cancel_All_Queued(&self.shared.latest);

			report.queued = queued.len();

			let keys: Vec<FlightKey> =
				coordinator.active.keys().cloned().collect();

			for key in keys {
				let (stage, cancel_requested, request) = coordinator
					.active
					.get(&key)
					.map(|entry| {
						(
							entry.stage,
							entry.Cancelled.Is_Cancelled(),
							entry.request,
						)
					})
					.unwrap_or((Stage::Settled, false, None));

				match stage {
					Stage::Preparing => {
						if !cancel_requested {
							if let Some(entry) =
								coordinator.active.get_mut(&key)
							{
								let _ = entry.Cancelled.Cancel();
							}

							if let Some(request) = request {
								requests.push(request);
							}
						}

						report.preparing += 1;
					},

					Stage::Committing => {
						coordinator.counters.deferred_cancels +=
							Common::Notice::ContainerCount::One();

						report.commits_left_running += 1;
					},

					_ => {},
				}
			}

			coordinator.Publish(&self.shared.latest);

			queued
		};

		for (entry, event) in queued {
			for waiter in entry.waiters {
				let _ = waiter.send(Outcome::Cancelled);
			}

			let _ = self.shared.completions.send(event);
		}

		for request in requests {
			let _ = self.operations.cancel(request).await;
		}

		report
	}

	/// Mark the runtime closed (new submissions are refused) and cancel every
	/// queued and preparing flight. Running commits still settle their waiters.
	pub async fn Shutdown(&self) -> CancelReport {
		{
			let mut coordinator = Lock(&self.shared);

			coordinator.closed = true;

			coordinator.Publish(&self.shared.latest);
		}

		self.Cancel_All().await
	}

	/// Whether `Shutdown` was called on this runtime.
	pub fn Is_Closed(&self) -> bool { Lock(&self.shared).closed }

	/// Current number of live operations (prepares plus commits).
	pub fn In_Flight(&self) -> usize { self.operations.in_flight() }

	/// Enforced operation concurrency bound (`max_in_flight +
	/// commit_capacity`); the operation permit pool additionally carries
	/// mailbox/batch headroom for settled tasks.
	pub fn Max_In_Flight(&self) -> usize {
		self.config.max_in_flight.saturating_add(self.config.commit_capacity)
	}

	/// Sanitized configuration this runtime was built with.
	pub fn Config(&self) -> &Configuration { &self.config }

	/// Newest published immutable snapshot.
	pub fn Snapshot(&self) -> Arc<Snapshot> {
		Arc::clone(&self.shared.latest.borrow())
	}

	/// Subscribe to newest-snapshot notifications (`Latest` coalesces).
	pub fn Subscribe(&self) -> watch::Receiver<Arc<Snapshot>> {
		self.shared.latest.subscribe()
	}

	/// Bounded ledger ring contents, oldest first.
	pub fn Ledger(&self) -> Vec<LedgerEntry> {
		Lock(&self.shared).ledger.iter().cloned().collect()
	}

	/// Point-in-time counters: owner counters plus the operation runtime's
	/// `MetricsSnapshot`.
	pub fn Metrics(&self) -> Metrics {
		let mut metrics = Lock(&self.shared).counters.clone();

		metrics.operations = self.operations.metrics();

		metrics
	}

	/// Subscribe to completion events broadcast by the proactor sink.
	pub fn Completions(&self) -> broadcast::Receiver<CompletionEvent> {
		self.shared.completions.subscribe()
	}
}

/// Lock the coordinator, recovering a poisoned guard through the shared
/// Hosted poison helper (every transition is synchronous and re-validates).
fn Lock<'a>(shared: &'a Shared_State) -> MutexGuard<'a, Coordinator> {
	shared.coordinator.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
}

use std::sync::{Arc, MutexGuard, OnceLock};

use Reactor::Actor::Spawn_Proactor::spawn_proactor;
use Reactor::Operation::Operations::Operations;
use Reactor::RequestSlab::RequestKey;
use tokio::sync::{broadcast, oneshot, watch};

use super::{
	Config::Configuration,
	Event::{CompletionEvent, LedgerEntry, Snapshot},
	Key::FlightKey,
	Metrics::Metrics,
	Outcome::{Failure, InstallGap, Outcome, Stage},
	Shared,
	State::{Coordinator, Flight, InstallProactor, Shared_State},
	Ticket::Ticket,
	Work::{Reply, Work},
};
