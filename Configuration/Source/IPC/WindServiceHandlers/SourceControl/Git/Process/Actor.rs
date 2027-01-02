//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Actor: single-owner git process lifecycle actor
//!
//! ## Contract
//!
//! - `GitProcessActor` is the one owner of tracked `git` invocations: their
//!   tokens, per-invocation generations, lifecycle state, spawned PIDs, bounded
//!   FIFO queue, cancellation signals, counters and recent-outcome ledger. It
//!   implements `Reactor::Actor::Reactor` with synchronous, non-blocking
//!   handlers: no I/O, no awaiting, no blocking and no task spawning happen
//!   inside `handle`.
//! - `Begin` admits immediately when a concurrency slot is free and the queue
//!   is empty, otherwise appends to the bounded FIFO queue, otherwise refuses
//!   with `Overloaded`. Queued invocations are answered through their deferred
//!   reply when a completion frees a slot.
//! - `Started` records the PID for a running token; a PID arriving after
//!   cancellation is answered with `CancelNow` so the worker kills the child.
//! - `Complete` is applied only when the token is tracked, the generation
//!   matches and the entry is not queued. Cancellation requested before the
//!   report wins over the worker's own outcome. Anything else is counted as a
//!   stale completion and changes no state.
//! - `Cancel` cancels every tracked invocation sharing a wire operation id
//!   (concurrent callers may reuse static ids such as `scm:status:branch`);
//!   `Cancel_Token` targets one token. Queued entries are removed and answered
//!   `Cancelled`; running entries move to `Cancelling`, fire their oneshot
//!   cancellation signal and return their PID for the caller to terminate.
//! - An entry whose cancellation signal cannot be delivered and that has no PID
//!   is abandoned (no worker ever took ownership): it is removed, its slot is
//!   released and the outcome is recorded.
//! - `Shutdown` closes the actor to new `Begin` commands, closes queued
//!   invocations with `BeginOutcome::Closed` and signals every running entry;
//!   completions for already-tracked entries still settle so counters and the
//!   snapshot stay truthful.
//! - After each command the actor publishes a fresh immutable `Arc<Status>` to
//!   `Reactor::Latest`, so readers never take a lock.
//!
//! ## Limits
//!
//! - Entries are bounded by `MaxInFlight + MaxQueue`; the ledger by
//!   `MaxLedger`; the mailbox by `CommandCapacity`.
//! - The actor does not terminate processes itself: the worker owns an
//!   `Hosted::Process::Child::Child`, terminates its tree on cancel/deadline, and
//!   kills and reaps it when the worker is dropped; `Cancel` also returns PIDs
//!   so the wire `git:cancel` handler can terminate them with the platform
//!   command it already used.
//! - Tokens are supplied by the handle's monotonic counter and never reused;
//!   generations are minted by the actor per `Begin` attempt.

/// One tracked `git` invocation owned by the actor.
struct Entry {
	/// Actor token supplied by the handle.
	Token: u64,

	/// Per-invocation generation minted at `Begin`.
	Generation: u64,

	/// Wire operation id used by `git:cancel`.
	OperationID: String,

	/// Working directory text the invocation was started for.
	Repo: Option<String>,

	/// Current lifecycle state.
	State: EntryState,

	/// Spawned PID once the worker reported it.
	PID: Option<u32>,

	/// Arrival sequence within the actor.
	Arrival: u64,

	/// Deferred admission reply; present only while queued.
	Reply: Option<oneshot::Sender<BeginOutcome>>,

	/// Cancellation signal sender fired on cancel/shutdown.
	CancelSignal: Option<oneshot::Sender<()>>,

	/// Cancellation receiver handed to the worker on admission; present only
	/// while queued.
	CancelWait: Option<oneshot::Receiver<()>>,
}

/// Single-owner actor for `git` subprocess lifecycle and PID accounting.
pub struct GitProcessActor {
	/// Tracked invocations keyed by actor token.
	Entries: BBTreeMap<u64, Entry>,

	/// Queued tokens in FIFO order.
	Queue: VecDeque<u64>,

	/// Number of admitted invocations that have not settled yet.
	InFlight: usize,

	/// Next per-invocation generation minted at `Begin`.
	NextGeneration: u64,

	/// Monotonic epoch advanced by shutdown.
	Epoch: u64,

	/// Monotonic ledger sequence.
	LedgerSequence: u64,

	/// Monotonic arrival sequence.
	Arrival: u64,

	/// Saturating lifecycle counters.
	Metrics: Metrics,

	/// Bounded recent-outcome ring, oldest first.
	Ledger: VecDeque<LedgerEntry>,

	/// Clamped bounds applied by this actor.
	Limits: Limits,

	/// Latest-value cell shared with the handle's status readers.
	Status: Latest<Arc<Status>>,

	/// Whether `Shutdown` has closed the actor to new invocations.
	Closed: bool,
}

/// Saturating increment helper for one lifecycle counter.
fn Bump(Counter: &mut u64) { *Counter = Counter.saturating_add(1); }

impl GitProcessActor {
	/// Creates an actor with `Bounds` (each ceiling clamped to at least one)
	/// publishing status to `Status`.
	pub fn new(Bounds: Limits, Status: Latest<Arc<Status>>) -> Self {
		Self {
			Entries: BBTreeMap::new(),

			Queue: VecDeque::new(),

			InFlight: 0,

			NextGeneration: 1,

			Epoch: 0,

			LedgerSequence: 0,

			Arrival: 0,

			Metrics: Metrics::default(),

			Ledger: VecDeque::new(),

			Limits: Limits {
				MaxInFlight: Bounds.MaxInFlight.max(1),

				MaxQueue: Bounds.MaxQueue.max(1),

				MaxLedger: Bounds.MaxLedger.max(1),

				CommandCapacity: Bounds.CommandCapacity.max(1),

				ExecTimeout: Bounds.ExecTimeout,
			},

			Status,

			Closed: false,
		}
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) {
		let mut Entries: Vec<EntryStatus> = self
			.Entries
			.values()
			.map(|Entry| {
				EntryStatus {
					Token: Entry.Token,

					Generation: Entry.Generation,

					OperationID: Entry.OperationID.clone(),

					Repo: Entry.Repo.clone(),

					State: Entry.State,

					PID: Entry.PID,

					Arrival: Entry.Arrival,
				}
			})
			.collect();

		Entries.sort_by_key(|Entry| Entry.Arrival);

		self.Status.publish(Arc::new(Status {
			Entries,

			InFlight: self.InFlight,

			Queued: self.Queue.len(),

			Metrics: self.Metrics.clone(),

			Ledger: self.Ledger.clone(),

			Closed: self.Closed,

			Epoch: self.Epoch,

			LastSequence: self.LedgerSequence,
		}));
	}

	/// Appends one bounded ledger entry.
	fn Note(&mut self, Token: Option<u64>, Generation: u64, Kind: LedgerKind) {
		self.LedgerSequence = self.LedgerSequence.saturating_add(1);

		while self.Ledger.len() >= self.Limits.MaxLedger {
			self.Ledger.pop_front();
		}

		self.Ledger.push_back(LedgerEntry {
			Sequence: self.LedgerSequence,

			Token,

			Generation,

			Kind,
		});
	}

	/// Counts and publishes one command refused after shutdown.
	fn Refuse_Closed(&mut self, Token: Option<u64>, out: &mut Outbox<Event>) {
		Bump(&mut self.Metrics.RefusedClosed);

		self.Note(Token, 0, LedgerKind::RefusedClosed);

		self.Publish();

		out.push(Event::RefusedClosed { Token });
	}

	/// Records one terminal settlement for `Token`/`Generation` and releases
	/// its concurrency slot. The entry must already have been removed.
	fn Settle(
		&mut self,

		Token: u64,

		Generation: u64,

		State: EntryState,

		PID: Option<u32>,

		Outcome: WorkerOutcome,

		out: &mut Outbox<Event>,
	) -> TerminalOutcome {
		let Terminal = if State == EntryState::Cancelling {
			TerminalOutcome::Cancelled
		} else {
			match Outcome {
				WorkerOutcome::Exited { ExitCode } => {
					TerminalOutcome::Finished { ExitCode }
				},

				WorkerOutcome::TimedOut => TerminalOutcome::TimedOut,

				WorkerOutcome::Cancelled => TerminalOutcome::Cancelled,

				WorkerOutcome::SpawnFailed => TerminalOutcome::SpawnFailed,

				WorkerOutcome::WaitFailed => TerminalOutcome::WaitFailed,
			}
		};

		Bump(&mut self.Metrics.Completed);

		let Kind = match Terminal {
			TerminalOutcome::Finished { ExitCode } => {
				Bump(&mut self.Metrics.Finished);

				LedgerKind::Finished { ExitCode }
			},

			TerminalOutcome::TimedOut => {
				Bump(&mut self.Metrics.TimedOut);

				LedgerKind::TimedOut
			},

			TerminalOutcome::Cancelled => {
				Bump(&mut self.Metrics.Cancelled);

				LedgerKind::Cancelled { Queued: false }
			},

			TerminalOutcome::SpawnFailed => {
				Bump(&mut self.Metrics.SpawnFailed);

				LedgerKind::SpawnFailed
			},

			TerminalOutcome::WaitFailed => {
				Bump(&mut self.Metrics.WaitFailed);

				LedgerKind::WaitFailed
			},
		};

		self.Note(Some(Token), Generation, Kind);

		out.push(Event::Completed { Token, Generation, Terminal, PID });

		Terminal
	}

	/// Removes an admitted invocation whose caller disappeared before a worker
	/// took ownership, releasing its slot.
	fn Abandon(
		&mut self,

		Token: u64,

		Generation: u64,

		out: &mut Outbox<Event>,
	) {
		self.Entries.remove(&Token);

		self.InFlight = self.InFlight.saturating_sub(1);

		Bump(&mut self.Metrics.Abandoned);

		self.Note(Some(Token), Generation, LedgerKind::Abandoned);

		out.push(Event::Abandoned { Token, Generation });
	}

	/// Removes one queued invocation, replies `Cancelled` and records it.
	fn Cancel_Queued(
		&mut self,

		Token: u64,

		Generation: u64,

		out: &mut Outbox<Event>,
	) -> Option<oneshot::Sender<BeginOutcome>> {
		self.Queue.retain(|Queued| *Queued != Token);

		let Removed = self.Entries.remove(&Token)?;

		Bump(&mut self.Metrics.Cancelled);

		Bump(&mut self.Metrics.QueuedCancelled);

		self.Note(
			Some(Token),
			Generation,
			LedgerKind::Cancelled { Queued: true },
		);

		out.push(Event::Cancelled { Token, Generation, Queued: true });

		Removed.Reply
	}

	/// Marks one running invocation cancelling, fires its signal and returns
	/// its PID. When the signal cannot be delivered and no PID was recorded,
	/// the entry is abandoned (counted as cancelled and abandoned) and `None`
	/// is returned.
	fn Request_Cancel_Running(
		&mut self,

		Token: u64,

		out: &mut Outbox<Event>,
	) -> Option<(u64, Option<u32>)> {
		let mut Generation = 0;

		let mut PID = None;

		let mut SignalFailed = false;

		if let Some(Entry) = self.Entries.get_mut(&Token) {
			Generation = Entry.Generation;

			PID = Entry.PID;

			match Entry.CancelSignal.take() {
				Some(Signal) => {
					if Signal.send(()).is_err() {
						SignalFailed = true;
					}
				},

				None => SignalFailed = true,
			}

			Entry.State = EntryState::Cancelling;
		}

		if SignalFailed && PID.is_none() {
			Bump(&mut self.Metrics.Cancelled);

			self.Abandon(Token, Generation, out);

			return None;
		}

		self.Note(
			Some(Token),
			Generation,
			LedgerKind::CancelRequested { Token },
		);

		out.push(Event::CancelRequested { Token, Generation, PID });

		Some((Generation, PID))
	}

	/// Admits queued invocations in FIFO order while a concurrency slot is
	/// free.
	fn Promote(&mut self, out: &mut Outbox<Event>) {
		while self.InFlight < self.Limits.MaxInFlight {
			let Some(Token) = self.Queue.pop_front() else {
				break;
			};

			let (Generation, Reply, CancelWait) = {
				let Some(Entry) = self.Entries.get_mut(&Token) else {
					continue;
				};

				if Entry.State != EntryState::Queued {
					continue;
				}

				(Entry.Generation, Entry.Reply.take(), Entry.CancelWait.take())
			};

			let (Some(Reply), Some(CancelWait)) = (Reply, CancelWait) else {
				// The queued entry lost its reply or cancellation channel: it
				// was never admitted, so no concurrency slot is released.
				self.Entries.remove(&Token);

				Bump(&mut self.Metrics.Abandoned);

				self.Note(Some(Token), Generation, LedgerKind::Abandoned);

				out.push(Event::Abandoned { Token, Generation });

				continue;
			};

			if let Some(Entry) = self.Entries.get_mut(&Token) {
				Entry.State = EntryState::Running;
			}

			self.InFlight = self.InFlight.saturating_add(1);

			Bump(&mut self.Metrics.Admitted);

			Bump(&mut self.Metrics.Promoted);

			self.Note(Some(Token), Generation, LedgerKind::Promoted);

			out.push(Event::Promoted { Token, Generation });

			if Reply
				.send(BeginOutcome::Admitted {
					Token,

					Generation,

					Cancel: CancelWait,
				})
				.is_err()
			{
				// The caller's admission receiver is gone; no worker will
				// ever take ownership of this slot.
				self.Abandon(Token, Generation, out);
			}
		}
	}
}

impl Reactor for GitProcessActor {
	type Command = Command;

	type Event = Event;

	fn handle(
		&mut self,

		command: Self::Command,

		out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Begin { Token, OperationID, Repo, Reply } => {
				if self.Closed {
					self.Refuse_Closed(Some(Token), out);

					let _ = Reply.send(BeginOutcome::Closed);

					return;
				}

				if self.Entries.contains_key(&Token) {
					Bump(&mut self.Metrics.DuplicateTokens);

					self.Note(Some(Token), 0, LedgerKind::DuplicateToken);

					self.Publish();

					out.push(Event::DuplicateToken { Token });

					let _ = Reply.send(BeginOutcome::Duplicate);

					return;
				}

				let Generation = self.NextGeneration;

				self.NextGeneration = self.NextGeneration.saturating_add(1);

				self.Arrival = self.Arrival.saturating_add(1);

				let Arrival = self.Arrival;

				let (CancelSignal, CancelWait) = oneshot::channel();

				Bump(&mut self.Metrics.Submitted);

				if self.InFlight < self.Limits.MaxInFlight
					&& self.Queue.is_empty()
				{
					self.InFlight = self.InFlight.saturating_add(1);

					self.Entries.insert(
						Token,
						Entry {
							Token,

							Generation,

							OperationID,

							Repo,

							State: EntryState::Running,

							PID: None,

							Arrival,

							Reply: None,

							CancelSignal: Some(CancelSignal),

							CancelWait: None,
						},
					);

					Bump(&mut self.Metrics.Admitted);

					self.Note(Some(Token), Generation, LedgerKind::Admitted);

					self.Publish();

					out.push(Event::Admitted { Token, Generation });

					if Reply
						.send(BeginOutcome::Admitted {
							Token,

							Generation,

							Cancel: CancelWait,
						})
						.is_err()
					{
						self.Abandon(Token, Generation, out);

						self.Publish();
					}
				} else if self.Queue.len() < self.Limits.MaxQueue {
					self.Entries.insert(
						Token,
						Entry {
							Token,

							Generation,

							OperationID,

							Repo,

							State: EntryState::Queued,

							PID: None,

							Arrival,

							Reply: Some(Reply),

							CancelSignal: Some(CancelSignal),

							CancelWait: Some(CancelWait),
						},
					);

					self.Queue.push_back(Token);

					let Depth = self.Queue.len();

					Bump(&mut self.Metrics.Queued);

					self.Note(
						Some(Token),
						Generation,
						LedgerKind::Queued { Depth },
					);

					self.Publish();

					out.push(Event::Queued { Token, Generation, Depth });
				} else {
					Bump(&mut self.Metrics.RejectedOverloaded);

					self.Note(
						Some(Token),
						Generation,
						LedgerKind::RejectedOverloaded,
					);

					self.Publish();

					out.push(Event::RejectedOverloaded { Token, Generation });

					let _ = Reply.send(BeginOutcome::Overloaded {
						MaxInFlight: self.Limits.MaxInFlight,

						MaxQueue: self.Limits.MaxQueue,
					});
				}
			},

			Command::Started { Token, Generation, PID, Reply } => {
				let Disposition = match self.Entries.get_mut(&Token) {
					Some(Entry)
						if Entry.Generation == Generation
							&& matches!(
								Entry.State,
								EntryState::Running | EntryState::Cancelling
							) =>
					{
						Entry.PID = Some(PID);

						if Entry.State == EntryState::Cancelling {
							StartedOutcome::CancelNow
						} else {
							StartedOutcome::Recorded
						}
					},

					_ => StartedOutcome::Stale,
				};

				match Disposition {
					StartedOutcome::Recorded => {
						Bump(&mut self.Metrics.Started);

						self.Note(
							Some(Token),
							Generation,
							LedgerKind::Started { PID },
						);

						self.Publish();

						out.push(Event::Started { Token, Generation, PID });

						let _ = Reply.send(StartedOutcome::Recorded);
					},

					StartedOutcome::CancelNow => {
						self.Publish();

						out.push(Event::Started { Token, Generation, PID });

						let _ = Reply.send(StartedOutcome::CancelNow);
					},

					StartedOutcome::Stale => {
						Bump(&mut self.Metrics.StaleCompletions);

						self.Note(
							Some(Token),
							Generation,
							LedgerKind::StaleCompletion,
						);

						self.Publish();

						out.push(Event::StaleCompletion { Token, Generation });

						let _ = Reply.send(StartedOutcome::Stale);
					},
				}
			},

			Command::Complete { Token, Generation, Outcome, Reply } => {
				let Tracked = self
					.Entries
					.get(&Token)
					.map(|Entry| (Entry.Generation, Entry.State, Entry.PID));

				let Some((Current, State, PID)) = Tracked else {
					Bump(&mut self.Metrics.StaleCompletions);

					self.Note(
						Some(Token),
						Generation,
						LedgerKind::StaleCompletion,
					);

					self.Publish();

					out.push(Event::StaleCompletion { Token, Generation });

					let _ = Reply
						.send(CompleteOutcome::Stale { Token, Generation });

					return;
				};

				if Current != Generation || State == EntryState::Queued {
					Bump(&mut self.Metrics.StaleCompletions);

					self.Note(
						Some(Token),
						Generation,
						LedgerKind::StaleCompletion,
					);

					self.Publish();

					out.push(Event::StaleCompletion { Token, Generation });

					let _ = Reply
						.send(CompleteOutcome::Stale { Token, Generation });

					return;
				}

				self.Entries.remove(&Token);

				self.InFlight = self.InFlight.saturating_sub(1);

				let Terminal =
					self.Settle(Token, Generation, State, PID, Outcome, out);

				if !self.Closed {
					self.Promote(out);
				}

				self.Publish();

				let _ = Reply.send(CompleteOutcome::Applied {
					Token,

					Generation,

					Terminal,
				});
			},

			Command::Cancel { OperationID, Reply } => {
				let mut Matches: Vec<(u64, u64)> = self
					.Entries
					.values()
					.filter(|Entry| Entry.OperationID == OperationID)
					.map(|Entry| (Entry.Arrival, Entry.Token))
					.collect();

				Matches.sort_unstable_by_key(|(Arrival, _)| *Arrival);

				let mut PIDs: Vec<u32> = Vec::new();

				let mut Matched = 0usize;

				let mut QueuedCancelled = 0usize;

				let mut AlreadyCancelling = 0usize;

				let mut Replies: Vec<oneshot::Sender<BeginOutcome>> =
					Vec::new();

				for (_, Token) in Matches {
					let State =
						self.Entries.get(&Token).map(|Entry| Entry.State);

					match State {
						Some(EntryState::Queued) => {
							let Generation = self
								.Entries
								.get(&Token)
								.map(|Entry| Entry.Generation)
								.unwrap_or(0);

							if let Some(Pending) =
								self.Cancel_Queued(Token, Generation, out)
							{
								Replies.push(Pending);
							}

							Matched += 1;

							QueuedCancelled += 1;
						},

						Some(EntryState::Running) => {
							Matched += 1;

							if let Some((_, PID)) =
								self.Request_Cancel_Running(Token, out)
							{
								if let Some(PID) = PID {
									PIDs.push(PID);
								}
							}
						},

						Some(EntryState::Cancelling) => {
							Matched += 1;

							AlreadyCancelling += 1;

							if let Some(PID) =
								self.Entries.get(&Token).and_then(|E| E.PID)
							{
								PIDs.push(PID);
							}
						},

						None => {},
					}
				}

				if Matched > 0 {
					Bump(&mut self.Metrics.CancelRequests);

					self.Note(
						None,
						0,
						LedgerKind::CancelByID { Matched, QueuedCancelled },
					);
				}

				self.Publish();

				for Pending in Replies {
					let _ =
						Pending.send(BeginOutcome::Cancelled { Queued: true });
				}

				out.push(Event::CancelByID {
					OperationID,

					Matched,

					QueuedCancelled,
				});

				let _ = Reply.send(CancelOutcome {
					Matched,

					PIDs,

					QueuedCancelled,

					AlreadyCancelling,
				});
			},

			Command::Cancel_Token { Token, Reply } => {
				let State = self.Entries.get(&Token).map(|Entry| Entry.State);

				match State {
					None => {
						let _ = Reply.send(CancelTokenOutcome::Unknown);
					},

					Some(EntryState::Queued) => {
						let Generation = self
							.Entries
							.get(&Token)
							.map(|Entry| Entry.Generation)
							.unwrap_or(0);

						let Pending =
							self.Cancel_Queued(Token, Generation, out);

						self.Publish();

						if let Some(Pending) = Pending {
							let _ = Pending
								.send(BeginOutcome::Cancelled { Queued: true });

							let _ = Reply.send(CancelTokenOutcome::Cancelled {
								Queued: true,

								PID: None,
							});
						} else {
							let _ = Reply.send(CancelTokenOutcome::Unknown);
						}
					},

					Some(EntryState::Running) => {
						let Signalled = self.Request_Cancel_Running(Token, out);

						self.Publish();

						let _ = Reply.send(match Signalled {
							Some((_, PID)) => {
								CancelTokenOutcome::Cancelled {
									Queued: false,

									PID,
								}
							},

							None => {
								CancelTokenOutcome::Cancelled {
									Queued: false,

									PID: None,
								}
							},
						});
					},

					Some(EntryState::Cancelling) => {
						let _ =
							Reply.send(CancelTokenOutcome::AlreadyCancelling {
								PID: self
									.Entries
									.get(&Token)
									.and_then(|E| E.PID),
							});
					},
				}
			},

			Command::Snapshot { Reply } => {
				Bump(&mut self.Metrics.Snapshots);

				let mut Entries: Vec<EntryStatus> = self
					.Entries
					.values()
					.map(|Entry| {
						EntryStatus {
							Token: Entry.Token,

							Generation: Entry.Generation,

							OperationID: Entry.OperationID.clone(),

							Repo: Entry.Repo.clone(),

							State: Entry.State,

							PID: Entry.PID,

							Arrival: Entry.Arrival,
						}
					})
					.collect();

				Entries.sort_by_key(|Entry| Entry.Arrival);

				let Count = Entries.len();

				self.Note(
					None,
					0,
					LedgerKind::SnapshotTaken { Entries: Count },
				);

				self.Publish();

				out.push(Event::SnapshotTaken { Entries: Count });

				let _ = Reply.send(Snapshot {
					Epoch: self.Epoch,

					InFlight: self.InFlight,

					Queued: self.Queue.len(),

					Entries,
				});
			},

			Command::Shutdown { Reply } => {
				if self.Closed {
					let _ = Reply.send(ShutdownOutcome::AlreadyClosed);

					return;
				}

				self.Closed = true;

				self.Epoch = self.Epoch.saturating_add(1);

				let QueuedTokens: Vec<u64> = self.Queue.drain(..).collect();

				let mut QueuedClosed = 0usize;

				for Token in QueuedTokens {
					let Generation = self
						.Entries
						.get(&Token)
						.map(|Entry| Entry.Generation)
						.unwrap_or(0);

					if let Some(Pending) =
						self.Cancel_Queued(Token, Generation, out)
					{
						let _ = Pending.send(BeginOutcome::Closed);

						QueuedClosed += 1;
					}
				}

				let mut Cancelled = 0usize;

				let Tokens: Vec<u64> = self.Entries.keys().copied().collect();

				for Token in Tokens {
					let State =
						self.Entries.get(&Token).map(|Entry| Entry.State);

					match State {
						Some(EntryState::Running) => {
							Cancelled += 1;

							let _ = self.Request_Cancel_Running(Token, out);
						},

						Some(EntryState::Cancelling) => {
							Cancelled += 1;
						},

						_ => {},
					}
				}

				Bump(&mut self.Metrics.Shutdowns);

				self.Note(
					None,
					0,
					LedgerKind::Shutdown { Cancelled, Queued: QueuedClosed },
				);

				self.Publish();

				out.push(Event::Shutdown { Cancelled, Queued: QueuedClosed });

				let _ = Reply.send(ShutdownOutcome::Closed {
					Cancelled,

					Queued: QueuedClosed,
				});
			},
		}
	}
}

use std::{collections::VecDeque, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use tokio::sync::oneshot;
use bbtree::unsync::BBTreeMap;

use super::{
	Command::Command,
	Event::Event,
	Limits::Limits,
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		CancelTokenOutcome,
		CompleteOutcome,
		ShutdownOutcome,
		StartedOutcome,
		TerminalOutcome,
		WorkerOutcome,
	},
	Snapshot::Snapshot,
	Status::{
		EntryState,
		EntryStatus,
		LedgerEntry,
		LedgerKind,
		Metrics,
		Status,
	},
};
