//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State: single coordinator and completion proactor
//!
//! ## Contract
//!
//! - `Shared_State` is the one process/runtime-owned record shared by the
//!   `Runtime` handle and the `InstallProactor` actor: the bounded coordinator,
//!   the `Latest<Arc<Snapshot>>` cell, the completion broadcast sender and the
//!   lazily bound `Operations<Reply, Failure>` handle.
//! - `Coordinator` owns every mutable fact of the proactor: active flights,
//!   queued flights, the request-key index, pool counts, counters, bounded
//!   ledger ring and last settlement. Every transition is a short synchronous
//!   method on it; the mutex is only the cross-task handoff between callers
//!   (`Runtime::Submit`/`Cancel`) and the actor (`InstallProactor::completed`),
//!   it is never held across an await and it owns no I/O.
//! - `Coordinator::On_Completion` accepts a settlement only when its
//!   generational `RequestKey` is the current request of a live flight
//!   (`request_index`); anything else is counted as `stale`, recorded in the
//!   ledger and emitted as `OutcomeLabel::Stale` without touching any flight.
//! - A prepare completion for an install flight (`Reply::Prepared`) is either
//!   discarded as `Cancelled` when the flight's cancellation scope was
//!   cancelled first, or transitions the same flight to `Committing` by
//!   admitting the non-cancellable commit operation (no timeout, detached
//!   handle, same `Work::commit`). The prepare request key is removed from the
//!   index before the commit key is inserted, so a late prepare completion can
//!   never commit after cancellation.
//! - A commit completion is applied only while its request key is current; once
//!   a commit has started the flight cannot be cancelled (`Runtime::Cancel`
//!   reports `CancelOutcome::Commit_In_Progress`), so a successful blocking
//!   install always reaches the post-install state update and its waiters
//!   instead of being abandoned half-committed.
//! - Every terminal settlement removes the flight, updates counters and the
//!   bounded ledger, records `last`, replies to every waiter once, pushes one
//!   `CompletionEvent` to the outbox and publishes a fresh snapshot; then
//!   `Pump` admits queued flights in FIFO order while a prepare permit is free.
//! - `Operations` is sized to `max_in_flight + commit_capacity` permits plus
//!   `completion_capacity + 64` headroom for settled tasks that still hold a
//!   permit while their completion waits in the bounded mailbox; the
//!   coordinator enforces the two classes separately (`active_prepares` and
//!   `active_commits`) so a commit admission is never refused by a prepare
//!   holding a permit.
//!
//! ## Limits
//!
//! - The coordinator mutex can be poisoned only by a panic inside a short
//!   synchronous transition; it is recovered through
//!   `Hosted::Poison::Recover::Fn` and the invariant is re-validated
//!   defensively (a missing index entry is treated as stale, a missing request
//!   index entry is removed without touching any flight).
//! - `Operations` admission is attempted while holding the coordinator lock but
//!   never awaits: `try_submit_with` only checks mailbox closure, takes a
//!   permit non-blockingly and spawns the attempt task.
//! - Cancellation is cooperative at await points inside the prepare handler; a
//!   synchronous digest/signature check already running finishes before the
//!   task observes cancellation, and its result is still discarded.
//! - The snapshot published by `Publish` is a point-in-time copy; the ledger
//!   and counters are the cumulative evidence.

use std::{
	collections::VecDeque,
	sync::{Arc, Mutex, OnceLock},
};

use Reactor::Actor::Outbox::Outbox;
use Reactor::Actor::Proactor::Proactor;
use Reactor::Latest::Latest;
use Reactor::Operation::Completion::Completion;
use Reactor::Operation::Operations::Operations;
use Reactor::Operation::Outcome::Outcome as OperationOutcome;
use Reactor::Operation::SubmitError::SubmitError;
use Reactor::RequestSlab::RequestKey;
use Reactor::Ring::Ring;
use tokio::sync::{broadcast, oneshot};

use super::{
	Config::Configuration,
	Event::{
		CompletionEvent,
		FlightView,
		LastSettlement,
		LedgerEntry,
		Snapshot,
	},
	Key::FlightKey,
	Metrics::Metrics,
	Outcome::{Failure, InstallGap, Outcome, OutcomeLabel, Stage},
	Plan::InstallPlan,
	Policy::Policy,
	Work::{Prepare_Handler, Reply, Work},
};

/// State shared by the `Runtime` handle and the `InstallProactor` actor.
pub(crate) struct Shared_State {
	/// Sanitized bounds and deadlines fixed at construction.
	pub(crate) config: Configuration,

	/// The one coordinator guarded for short synchronous transitions.
	pub(crate) coordinator: Mutex<Coordinator>,

	/// Latest published snapshot; readers borrow it without taking the lock.
	pub(crate) latest: Latest<Arc<Snapshot>>,

	/// Bounded completion event broadcast channel (fed by the actor sink).
	pub(crate) completions: broadcast::Sender<CompletionEvent>,

	/// Operation runtime bound to the actor's completion mailbox; set once
	/// immediately after the actor is spawned.
	pub(crate) operations: OnceLock<Operations<Reply, Failure>>,
}

/// One logical flight owned by the coordinator.
pub(crate) struct Flight {
	/// Logical single-flight key.
	pub(crate) key: FlightKey,

	/// Injectable work plan; cloned into each admitted attempt factory.
	pub(crate) work: Work,

	/// Generational key of the live operation, when admitted.
	pub(crate) request: Option<RequestKey>,

	/// Current lifecycle stage.
	pub(crate) stage: Stage,

	/// One-shot replies for every caller awaiting this flight.
	pub(crate) waiters: Vec<oneshot::Sender<Outcome>>,

	/// Cancellation scope cancelled while the prepare stage was live; blocks
	/// commit. One `Hosted::Time::Scope::Scope` handle, not a private bool.
	pub(crate) Cancelled: Hosted::Time::Scope::Scope,

	/// Duplicate callers coalesced onto this flight after the first.
	pub(crate) coalesced: u64,
}

impl Flight {
	/// Build a new queued flight with its first waiter.
	pub(crate) fn New(work: Work, waiter: oneshot::Sender<Outcome>) -> Self {
		Self {
			key: work.key.clone(),

			work,

			request: None,

			stage: Stage::Queued,

			waiters: vec![waiter],

			Cancelled: Hosted::Time::Scope::Scope::New(),

			coalesced: 0,
		}
	}

	/// Observable view of this flight.
	fn View(&self) -> FlightView {
		FlightView {
			key: self.key.clone(),

			stage: self.stage,

			request: self.request,

			waiters: self.waiters.len(),

			coalesced: self.coalesced,

			cancel_requested: self.Cancelled.Is_Cancelled(),
		}
	}
}

/// What a settled prepare completion asks the coordinator to do next.
enum Decision {
	/// Finish the flight with this outcome.
	Finalize(Outcome),

	/// The prepare succeeded; admit the non-cancellable commit for this plan.
	Start_Commit { work: Work, plan: InstallPlan },
}

/// The one mutable state owner of the extension install/download proactor.
pub(crate) struct Coordinator {
	/// Active (preparing or committing) flights keyed by logical key.
	pub(crate) active: BBTreeMap<FlightKey, Flight>,

	/// Current generational request key to logical flight key index.
	pub(crate) request_index: BBTreeMap<RequestKey, FlightKey>,

	/// Queued flights in FIFO admission order.
	pub(crate) queue: VecDeque<Flight>,

	/// Number of prepare/download operations holding a permit.
	pub(crate) active_prepares: usize,

	/// Number of commit operations holding a permit.
	pub(crate) active_commits: usize,

	/// Monotonic snapshot publish sequence.
	pub(crate) sequence: u64,

	/// Whether the runtime was shut down.
	pub(crate) closed: bool,

	/// Cumulative counters (the `operations` field is filled by `Runtime`).
	pub(crate) counters: Metrics,

	/// Bounded ring of recent settlements and stale drops.
	pub(crate) ledger: Ring<LedgerEntry>,

	/// Most recent settlement, when any.
	pub(crate) last: Option<LastSettlement>,
}

impl Coordinator {
	/// Build an empty coordinator with a zeroed ledger ring.
	pub(crate) fn New(config: &Configuration) -> Self {
		Self {
			active: BBTreeMap::new(),

			request_index: BBTreeMap::new(),

			queue: VecDeque::new(),

			active_prepares: 0,

			active_commits: 0,

			sequence: 0,

			closed: false,

			counters: Metrics::default(),

			ledger: Ring::new(config.ledger_capacity),

			last: None,
		}
	}

	/// Publish a fresh immutable snapshot to the `Latest` cell.
	pub(crate) fn Publish(&mut self, latest: &Latest<Arc<Snapshot>>) {
		self.sequence = self.sequence.wrapping_add(1);

		latest.publish(Arc::new(Snapshot {
			sequence: self.sequence,

			active: self.active.values().map(Flight::View).collect(),

			queued: self.queue.iter().map(Flight::View).collect(),

			active_prepares: self.active_prepares,

			active_commits: self.active_commits,

			closed: self.closed,

			last: self.last.clone(),
		}));
	}

	/// Push one bounded ledger entry and count an eviction.
	pub(crate) fn Record(&mut self, entry: LedgerEntry) {
		if self.ledger.push(entry).is_some() {
			self.counters.ledger_dropped +=
				Common::Notice::ContainerCount::One();
		}
	}

	/// Remove one active flight, unindex its request key and release its
	/// stage count. Returns `None` when the flight is no longer active.
	pub(crate) fn Remove_Active(
		&mut self,

		flight_key: &FlightKey,
	) -> Option<Flight> {
		let flight = self.active.remove(flight_key)?;

		if let Some(request) = flight.request {
			if self.request_index.get(&request) == Some(flight_key) {
				self.request_index.remove(&request);
			}
		}

		match flight.stage {
			Stage::Preparing => {
				self.active_prepares = self.active_prepares.saturating_sub(1);
			},

			Stage::Committing => {
				self.active_commits = self.active_commits.saturating_sub(1);
			},

			_ => {},
		}

		Some(flight)
	}

	/// Record and deliver one terminal settlement for an already-removed
	/// flight.
	pub(crate) fn Settle(
		&mut self,

		flight: Flight,

		request_key: Option<RequestKey>,

		outcome: Outcome,

		latest: &Latest<Arc<Snapshot>>,

		out: &mut Outbox<CompletionEvent>,
	) {
		let label = outcome.Label();

		let detail = outcome.Detail();

		let stage = flight.stage;

		let waiters = flight.waiters.len();

		let flight_key = flight.key.clone();

		match label {
			OutcomeLabel::Delivered => {
				self.counters.completed += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::Failed => {
				self.counters.failed += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::Degraded => {
				self.counters.degraded += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::Gap => {
				self.counters.gaps += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::Cancelled => {
				self.counters.cancelled += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::TimedOut => {
				self.counters.timed_out += Common::Notice::ContainerCount::One()
			},

			OutcomeLabel::Stale => {
				self.counters.stale += Common::Notice::ContainerCount::One()
			},
		}

		self.Record(LedgerEntry {
			key: Some(flight_key.clone()),

			request: request_key,

			outcome: label,

			stage,

			waiters,

			detail: detail.clone(),
		});

		self.last = Some(LastSettlement {
			flight: flight_key.clone(),

			outcome: label,

			stage,

			detail: detail.clone(),
		});

		// Reply to every waiter once. A caller that dropped its ticket only
		// makes its own send fail; the others still receive the settlement.
		for waiter in flight.waiters {
			let _ = waiter.send(outcome.clone());
		}

		out.push(CompletionEvent {
			key: request_key,

			flight: Some(flight_key),

			outcome: label,

			stage,

			waiters,

			detail,
		});

		self.Publish(latest);
	}

	/// Reject a completion whose request key is not the current request of a
	/// live flight: count it, record it in the ledger and emit a `Stale`
	/// event without touching any flight or waiter.
	pub(crate) fn Reject_Stale(
		&mut self,

		request_key: RequestKey,

		latest: &Latest<Arc<Snapshot>>,

		out: &mut Outbox<CompletionEvent>,
	) {
		self.counters.stale += Common::Notice::ContainerCount::One();

		let detail = Some(String::from(
			"completion rejected: stale or unknown request key",
		));

		self.Record(LedgerEntry {
			key: None,

			request: Some(request_key),

			outcome: OutcomeLabel::Stale,

			stage: Stage::Settled,

			waiters: 0,

			detail: detail.clone(),
		});

		out.push(CompletionEvent {
			key: Some(request_key),

			flight: None,

			outcome: OutcomeLabel::Stale,

			stage: Stage::Settled,

			waiters: 0,

			detail,
		});

		self.Publish(latest);
	}

	/// React to one operation settlement.
	pub(crate) fn On_Completion(
		&mut self,

		completion: Completion<Reply, Failure>,

		operations: Option<&Operations<Reply, Failure>>,

		config: &Configuration,

		latest: &Latest<Arc<Snapshot>>,

		out: &mut Outbox<CompletionEvent>,
	) {
		let request_key = completion.key;

		let Some(flight_key) = self.request_index.get(&request_key).cloned()
		else {
			self.Reject_Stale(request_key, latest, out);

			return;
		};

		if !self.active.contains_key(&flight_key) {
			// Defensive: the index and the active map disagree. Drop the
			// dangling index entry and record the completion as stale.
			self.request_index.remove(&request_key);

			self.Reject_Stale(request_key, latest, out);

			return;
		}

		let decision = {
			let Some(flight) = self.active.get(&flight_key) else {
				return;
			};

			match completion.outcome {
				OperationOutcome::Completed(reply) => {
					if flight.Cancelled.Is_Cancelled()
						&& flight.stage == Stage::Preparing
					{
						// Cancellation won the race before the commit stage
						// started: discard the prepared result and never
						// commit.
						Decision::Finalize(Outcome::Cancelled)
					} else {
						match (flight.stage, reply) {
							(Stage::Preparing, Reply::Value(value)) => {
								Decision::Finalize(Outcome::Delivered(value))
							},

							(Stage::Preparing, Reply::Prepared(plan)) => {
								if flight.work.commit.is_some() {
									Decision::Start_Commit {
										work: flight.work.clone(),

										plan,
									}
								} else {
									Decision::Finalize(Outcome::Failed(
										Failure {
											stage: Stage::Preparing,

											message: String::from(
												"extension operation \
												 returned an install plan \
												 without a commit handler",
											),
										},
									))
								}
							},

							(Stage::Committing, Reply::Value(value)) => {
								Decision::Finalize(Outcome::Delivered(value))
							},

							(Stage::Committing, Reply::Prepared(_)) => {
								Decision::Finalize(Outcome::Failed(Failure {
									stage: Stage::Committing,

									message: String::from(
										"extension commit returned a \
											 prepare payload",
									),
								}))
							},

							_ => {
								Decision::Finalize(Outcome::Failed(Failure {
									stage: flight.stage,

									message: String::from(
										"extension operation settled in an \
										 unexpected stage",
									),
								}))
							},
						}
					}
				},

				OperationOutcome::Failed(failure) => {
					if flight.Cancelled.Is_Cancelled()
						&& flight.stage == Stage::Preparing
					{
						Decision::Finalize(Outcome::Cancelled)
					} else {
						Decision::Finalize(Outcome::Failed(failure))
					}
				},

				OperationOutcome::Degraded(failure) => {
					Decision::Finalize(Outcome::Degraded(failure))
				},

				OperationOutcome::Cancelled => {
					Decision::Finalize(Outcome::Cancelled)
				},

				OperationOutcome::TimedOut => {
					Decision::Finalize(Outcome::TimedOut)
				},
			}
		};

		match decision {
			Decision::Start_Commit { work, plan } => {
				let Some(operations) = operations else {
					self.counters.commit_failures +=
						Common::Notice::ContainerCount::One();

					if let Some(flight) = self.Remove_Active(&flight_key) {
						self.Settle(
							flight,
							Some(request_key),
							Outcome::Failed(Failure {
								stage: Stage::Committing,

								message: String::from(
									"extension commit could not be \
									 admitted: the coordinator is not ready",
								),
							}),
							latest,
							out,
						);
					}

					return;
				};

				let Some(commit) = work.commit.clone() else {
					self.counters.commit_failures +=
						Common::Notice::ContainerCount::One();

					if let Some(flight) = self.Remove_Active(&flight_key) {
						self.Settle(
							flight,
							Some(request_key),
							Outcome::Failed(Failure {
								stage: Stage::Committing,

								message: String::from(
									"extension commit could not be \
									 admitted: no commit handler",
								),
							}),
							latest,
							out,
						);
					}

					self.Pump(Some(operations), config, latest, out);

					return;
				};

				let factory = move |_attempt: u32| {
					let commit = commit.clone();

					let plan = plan.clone();

					async move { commit(plan).await }
				};

				let policy = Policy::From_Config(config);

				// A commit is never given a deadline and its handle is
				// detached: once the blocking install starts, nothing in this
				// runtime can cancel or time it out half-committed.
				match operations.try_submit_with(factory, policy, None) {
					Ok(handle) => {
						let commit_key = handle.key();

						handle.detach();

						self.request_index.remove(&request_key);

						self.request_index
							.insert(commit_key, flight_key.clone());

						if let Some(flight) = self.active.get_mut(&flight_key) {
							flight.request = Some(commit_key);

							flight.stage = Stage::Committing;
						}

						self.active_prepares =
							self.active_prepares.saturating_sub(1);

						self.active_commits += 1;

						self.counters.commits_started +=
							Common::Notice::ContainerCount::One();

						self.Publish(latest);

						// The prepare permit just freed: admit the next queued
						// flight, if any, while the commit runs.
						self.Pump(Some(operations), config, latest, out);
					},

					Err(error) => {
						let message = match error {
							SubmitError::Overloaded(_) => {
								String::from(
									"extension commit could not be admitted: \
								 commit capacity exhausted",
								)
							},

							SubmitError::Closed(_) => {
								String::from(
									"extension commit could not be admitted: the \
								 coordinator is closed",
								)
							},
						};

						self.counters.commit_failures +=
							Common::Notice::ContainerCount::One();

						if let Some(flight) = self.Remove_Active(&flight_key) {
							self.Settle(
								flight,
								Some(request_key),
								Outcome::Failed(Failure {
									stage: Stage::Committing,

									message,
								}),
								latest,
								out,
							);
						}

						self.Pump(Some(operations), config, latest, out);
					},
				}
			},

			Decision::Finalize(outcome) => {
				if let Some(flight) = self.Remove_Active(&flight_key) {
					self.Settle(
						flight,
						Some(request_key),
						outcome,
						latest,
						out,
					);
				}

				self.Pump(operations, config, latest, out);
			},
		}
	}

	/// Admit queued flights in FIFO order while a prepare permit is free.
	pub(crate) fn Pump(
		&mut self,

		operations: Option<&Operations<Reply, Failure>>,

		config: &Configuration,

		latest: &Latest<Arc<Snapshot>>,

		out: &mut Outbox<CompletionEvent>,
	) {
		let Some(operations) = operations else {
			return;
		};

		let max_in_flight = config.max_in_flight.max(1);

		let mut changed = false;

		while !self.closed && self.active_prepares < max_in_flight {
			let Some(mut flight) = self.queue.pop_front() else {
				break;
			};

			match Admit_Prepare(operations, &flight.work, config) {
				Ok(request_key) => {
					flight.request = Some(request_key);

					flight.stage = Stage::Preparing;

					self.request_index.insert(request_key, flight.key.clone());

					self.active.insert(flight.key.clone(), flight);

					self.active_prepares += 1;

					self.counters.admitted +=
						Common::Notice::ContainerCount::One();

					changed = true;
				},

				Err(outcome) => {
					self.Settle(flight, None, outcome, latest, out);

					changed = true;
				},
			}
		}

		if changed {
			self.Publish(latest);
		}
	}

	/// Admit one new flight's prepare/download attempt sequence and index it
	/// as active. Returns the generational request key, or the pre-admission
	/// refusal; a refused flight is dropped and nothing is left indexed.
	pub(crate) fn Admit_New(
		&mut self,

		mut flight: Flight,

		operations: &Operations<Reply, Failure>,

		config: &Configuration,
	) -> Result<RequestKey, Outcome> {
		match Admit_Prepare(operations, &flight.work, config) {
			Ok(request_key) => {
				flight.request = Some(request_key);

				flight.stage = Stage::Preparing;

				self.request_index.insert(request_key, flight.key.clone());

				self.active.insert(flight.key.clone(), flight);

				self.active_prepares += 1;

				self.counters.submitted +=
					Common::Notice::ContainerCount::One();

				self.counters.admitted += Common::Notice::ContainerCount::One();

				Ok(request_key)
			},

			Err(outcome) => Err(outcome),
		}
	}

	/// Cancel one queued flight: remove it from the FIFO, count and record the
	/// cancellation, publish a snapshot and return the removed flight with
	/// the event the caller must broadcast after releasing the lock.
	pub(crate) fn Cancel_Queued(
		&mut self,

		flight_key: &FlightKey,

		latest: &Latest<Arc<Snapshot>>,
	) -> Option<(Flight, CompletionEvent)> {
		let index =
			self.queue.iter().position(|flight| &flight.key == flight_key)?;

		let flight = self.queue.remove(index)?;

		let detail = Some(String::from("cancelled while queued"));

		self.counters.cancelled += Common::Notice::ContainerCount::One();

		self.Record(LedgerEntry {
			key: Some(flight.key.clone()),

			request: None,

			outcome: OutcomeLabel::Cancelled,

			stage: Stage::Queued,

			waiters: flight.waiters.len(),

			detail: detail.clone(),
		});

		self.last = Some(LastSettlement {
			flight: flight.key.clone(),

			outcome: OutcomeLabel::Cancelled,

			stage: Stage::Queued,

			detail: detail.clone(),
		});

		let event = CompletionEvent {
			key: None,

			flight: Some(flight.key.clone()),

			outcome: OutcomeLabel::Cancelled,

			stage: Stage::Queued,

			waiters: flight.waiters.len(),

			detail,
		};

		self.Publish(latest);

		Some((flight, event))
	}

	/// Cancel every queued flight in FIFO order, recording each one. The
	/// caller replies to the waiters and broadcasts the events after
	/// releasing the lock.
	pub(crate) fn Cancel_All_Queued(
		&mut self,

		latest: &Latest<Arc<Snapshot>>,
	) -> Vec<(Flight, CompletionEvent)> {
		let mut cancelled: Vec<(Flight, CompletionEvent)> = Vec::new();

		while let Some(flight) = self.queue.pop_front() {
			let detail = Some(String::from("cancelled while queued"));

			self.counters.cancelled += Common::Notice::ContainerCount::One();

			self.Record(LedgerEntry {
				key: Some(flight.key.clone()),

				request: None,

				outcome: OutcomeLabel::Cancelled,

				stage: Stage::Queued,

				waiters: flight.waiters.len(),

				detail: detail.clone(),
			});

			self.last = Some(LastSettlement {
				flight: flight.key.clone(),

				outcome: OutcomeLabel::Cancelled,

				stage: Stage::Queued,

				detail: detail.clone(),
			});

			let event = CompletionEvent {
				key: None,

				flight: Some(flight.key.clone()),

				outcome: OutcomeLabel::Cancelled,

				stage: Stage::Queued,

				waiters: flight.waiters.len(),

				detail,
			};

			cancelled.push((flight, event));
		}

		if !cancelled.is_empty() {
			self.Publish(latest);
		}

		cancelled
	}
}

/// Admit one prepare/download attempt sequence to `Operations` without
/// waiting for a permit.
fn Admit_Prepare(
	operations: &Operations<Reply, Failure>,

	work: &Work,

	config: &Configuration,
) -> Result<RequestKey, Outcome> {
	let prepare: Prepare_Handler = work.prepare.clone();

	let factory = move |attempt: u32| {
		let prepare = prepare.clone();

		async move { prepare(attempt).await }
	};

	let policy = Policy::From_Config(config);

	match operations.try_submit_with(factory, policy, Some(config.timeout)) {
		Ok(handle) => {
			let key = handle.key();

			// The coordinator owns the waiters; detaching the operation handle
			// means dropping it never cancels the shared flight.
			handle.detach();

			Ok(key)
		},

		Err(SubmitError::Overloaded(_)) => {
			Err(Outcome::Gap(InstallGap::Overloaded {
				max_in_flight: config.max_in_flight.max(1),

				max_queue: config.max_queue,
			}))
		},

		Err(SubmitError::Closed(_)) => Err(Outcome::Gap(InstallGap::Closed)),
	}
}

/// Completion-driven actor: reacts to settled operations and drives the
/// coordinator. It never runs gallery or VSIX work itself.
pub(crate) struct InstallProactor {
	/// Shared coordinator and operation runtime.
	pub(crate) shared: Arc<Shared_State>,
}

impl Proactor for InstallProactor {
	type Completion = Completion<Reply, Failure>;

	type Event = CompletionEvent;

	fn completed(
		&mut self,

		completion: Completion<Reply, Failure>,

		out: &mut Outbox<CompletionEvent>,
	) {
		let mut coordinator = self
			.shared
			.coordinator
			.lock()
			.unwrap_or_else(Hosted::Poison::Recover::Fn);

		coordinator.On_Completion(
			completion,
			self.shared.operations.get(),
			&self.shared.config,
			&self.shared.latest,
			out,
		);
	}
}

use bbtree::unsync::BBTreeMap;