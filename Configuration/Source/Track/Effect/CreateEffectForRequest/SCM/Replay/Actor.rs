//! # CreateEffectForRequest::SCM::Replay::Actor: single-owner retained SCM replay log
//!
//! ## Contract
//!
//! - `SCMReplayActor` is the one owner of the retained provider-scoped
//!   `sky://scm/command` payloads. It implements `Reactor::Actor::Reactor` with
//!   synchronous, non-blocking handlers: no I/O, no awaiting and no spawning
//!   happen inside `handle`.
//! - `Record` appends a payload for a provider handle, compacting a
//!   `spliceResourceStates` command into the immediately preceding splice for
//!   the same provider exactly like the legacy log, and evicts the oldest
//!   entries when the per-provider ceiling is reached.
//! - `Forget` drops one provider log and advances the generation so a later
//!   registration of the same handle never shares the previous log.
//! - Every generation-tagged write is checked against the provider's current
//!   generation; a mismatch is recorded as `Stale` and changes no state.
//! - `Shutdown` clears every provider log and refuses later writes with a typed
//!   `Closed` outcome.
//! - After each command the actor publishes a fresh immutable `Arc<Status>` to
//!   `Reactor::Latest`, so readers never take a lock or the write gate.
//!
//! ## Limits
//!
//! - Retained payloads are process-local and are not persisted to disk.
//! - Provider-table eviction removes the least recently touched provider when
//!   `Limits::MaxProviders` would be exceeded; the evicted log is counted and
//!   recorded in the ledger.
//! - The actor does not emit renderer events; the transport layer keeps its
//!   existing best-effort emit path. Events are observational only.

use std::{
	collections::{BTreeMap, VecDeque},
	sync::Arc,
};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};
use serde_json::Value;

use super::{
	Command::Command,
	Event::Event,
	Limits::Limits,
	Outcome::{ForgetOutcome, RecordOutcome, ShutdownOutcome},
	Snapshot::Snapshot,
	Status::{LedgerEntry, LedgerKind, Metrics, ProviderStatus, Status},
};

/// One provider's retained replay log.
struct ProviderLog {
	/// Generation minted when this provider instance was first recorded.
	Generation:u64,

	/// Retained payloads in arrival order.
	Commands:Vec<Value>,

	/// Cumulative commands evicted from this provider's log.
	Dropped:u64,

	/// Actor-local touch counter used for least-recently-used eviction.
	LastTouch:u64,
}

/// Single-owner actor for the retained SCM UI command log.
pub struct SCMReplayActor {
	/// Provider logs keyed by SCM provider handle.
	Providers:BTreeMap<u32, ProviderLog>,

	/// Next generation minted for a provider instance.
	NextGeneration:u64,

	/// Monotonic clearing epoch exposed in `Snapshot::Epoch`.
	Epoch:u64,

	/// Monotonic ledger sequence.
	Sequence:u64,

	/// Actor-local touch counter.
	Touch:u64,

	/// Saturating lifecycle counters.
	Metrics:Metrics,

	/// Bounded recent-outcome ring, oldest first.
	Ledger:VecDeque<LedgerEntry>,

	/// Clamped bounds applied by this actor.
	Limits:Limits,

	/// Latest-value cell shared with the handle's status readers.
	Status:Latest<Arc<Status>>,

	/// Whether `Shutdown` has closed the actor to writes.
	Closed:bool,
}

impl SCMReplayActor {
	/// Creates an actor with `Bounds` (each ceiling clamped to at least one)
	/// publishing status to `Status`.
	pub fn new(Bounds:Limits, Status:Latest<Arc<Status>>) -> Self {
		Self {
			Providers:BTreeMap::new(),

			NextGeneration:1,

			Epoch:0,

			Sequence:0,

			Touch:0,

			Metrics:Metrics::default(),

			Ledger:VecDeque::new(),

			Limits:Limits {
				MaxRetained:Bounds.MaxRetained.max(1),

				MaxProviders:Bounds.MaxProviders.max(1),

				MaxLedger:Bounds.MaxLedger.max(1),

				CommandCapacity:Bounds.CommandCapacity.max(1),
			},

			Status,

			Closed:false,
		}
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) {
		let Providers:BTreeMap<u32, ProviderStatus> = self
			.Providers
			.iter()
			.map(|(Handle, Provider)| {
				(
					*Handle,
					ProviderStatus {
						Generation:Provider.Generation,

						Retained:Provider.Commands.len(),

						Dropped:Provider.Dropped,
					},
				)
			})
			.collect();

		self.Status.publish(Arc::new(Status {
			Providers,

			Metrics:self.Metrics.clone(),

			Ledger:self.Ledger.clone(),

			Closed:self.Closed,

			LastSequence:self.Sequence,
		}));
	}

	/// Appends one bounded ledger entry.
	fn Note(&mut self, Handle:Option<u32>, Generation:u64, Kind:LedgerKind) {
		self.Sequence = self.Sequence.saturating_add(1);

		while self.Ledger.len() >= self.Limits.MaxLedger {
			self.Ledger.pop_front();
		}

		self.Ledger.push_back(LedgerEntry {
			Sequence:self.Sequence,

			Handle,

			Generation,

			Kind,
		});
	}

	/// Counts and publishes one write refused after shutdown.
	fn Refuse_Closed(&mut self, Handle:Option<u32>, out:&mut Outbox<Event>) {
		self.Metrics.RefusedClosed =
			self.Metrics.RefusedClosed.saturating_add(1);

		self.Note(Handle, 0, LedgerKind::RefusedClosed);

		self.Publish();

		out.push(Event::RefusedClosed);
	}
}

impl Reactor for SCMReplayActor {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, command:Self::Command, out:&mut Outbox<Self::Event>) {
		match command {
			Command::Record { Handle, Payload, ExpectedGeneration, Reply } => {
				if self.Closed {
					self.Refuse_Closed(Some(Handle), out);

					let _ = Reply.send(RecordOutcome::Closed);

					return;
				}

				let Current = self
					.Providers
					.get(&Handle)
					.map(|Provider| Provider.Generation)
					.unwrap_or(0);

				if let Some(Expected) = ExpectedGeneration {
					if Current != Expected {
						self.Metrics.StaleRejected =
							self.Metrics.StaleRejected.saturating_add(1);

						self.Note(
							Some(Handle),
							Expected,
							LedgerKind::StaleRejected,
						);

						self.Publish();

						out.push(Event::StaleRejected {
							Handle,
							Expected,
							Current,
						});

						let _ = Reply
							.send(RecordOutcome::Stale { Expected, Current });

						return;
					}
				}

				if !self.Providers.contains_key(&Handle)
					&& self.Providers.len() >= self.Limits.MaxProviders
				{
					if let Some(EvictHandle) = self
						.Providers
						.iter()
						.min_by_key(|(_, Provider)| Provider.LastTouch)
						.map(|(Handle, _)| *Handle)
					{
						if let Some(Removed) =
							self.Providers.remove(&EvictHandle)
						{
							let Dropped = Removed.Commands.len();

							self.Metrics.Evicted = self
								.Metrics
								.Evicted
								.saturating_add(Dropped as u64);

							self.Note(
								Some(EvictHandle),
								Removed.Generation,
								LedgerKind::Evicted { Dropped },
							);

							out.push(Event::Evicted {
								Handle:EvictHandle,

								Generation:Removed.Generation,

								Dropped,
							});
						}
					}
				}

				self.Touch = self.Touch.saturating_add(1);

				let Generation = match self.Providers.get(&Handle) {
					Some(Existing) => Existing.Generation,

					None => {
						let Minted = self.NextGeneration;

						self.NextGeneration =
							self.NextGeneration.saturating_add(1);

						self.Providers.insert(
							Handle,
							ProviderLog {
								Generation:Minted,

								Commands:Vec::new(),

								Dropped:0,

								LastTouch:self.Touch,
							},
						);

						Minted
					},
				};

				let mut Outcome = RecordOutcome::Appended { Generation };

				let mut Ledger:Option<LedgerKind> = None;

				let mut Emitted:Option<Event> = None;

				if let Some(Provider) = self.Providers.get_mut(&Handle) {
					Provider.LastTouch = self.Touch;

					let Compacted = super::IsSplice(&Payload)
						&& Provider
							.Commands
							.last_mut()
							.map(|Last| {
								super::IsSplice(Last)
									&& super::MergeSplice(Last, &Payload)
							})
							.unwrap_or(false);

					if Compacted {
						self.Metrics.Compacted =
							self.Metrics.Compacted.saturating_add(1);

						Outcome = RecordOutcome::Compacted { Generation };

						Ledger = Some(LedgerKind::Compacted);

						Emitted = Some(Event::Compacted { Handle, Generation });
					} else {
						Provider.Commands.push(Payload);

						self.Metrics.Recorded =
							self.Metrics.Recorded.saturating_add(1);

						let Excess = Provider
							.Commands
							.len()
							.saturating_sub(self.Limits.MaxRetained);

						if Excess > 0 {
							Provider.Commands.drain(..Excess);

							Provider.Dropped =
								Provider.Dropped.saturating_add(Excess as u64);

							self.Metrics.Evicted = self
								.Metrics
								.Evicted
								.saturating_add(Excess as u64);

							Outcome = RecordOutcome::Evicted {
								Generation,

								Dropped:Excess,
							};

							Ledger =
								Some(LedgerKind::Evicted { Dropped:Excess });

							Emitted = Some(Event::Evicted {
								Handle,
								Generation,
								Dropped:Excess,
							});
						} else {
							let Retained = Provider.Commands.len();

							Ledger = Some(LedgerKind::Recorded);

							Emitted = Some(Event::Recorded {
								Handle,
								Generation,
								Retained,
							});
						}
					}
				}

				if let Some(Kind) = Ledger {
					self.Note(Some(Handle), Generation, Kind);
				}

				if let Some(Event) = Emitted {
					out.push(Event);
				}

				self.Publish();

				let _ = Reply.send(Outcome);
			},

			Command::Forget { Handle, ExpectedGeneration, Reply } => {
				if self.Closed {
					self.Refuse_Closed(Some(Handle), out);

					let _ = Reply.send(ForgetOutcome::Closed);

					return;
				}

				let Current = self
					.Providers
					.get(&Handle)
					.map(|Provider| Provider.Generation)
					.unwrap_or(0);

				if let Some(Expected) = ExpectedGeneration {
					if Current != Expected {
						self.Metrics.StaleRejected =
							self.Metrics.StaleRejected.saturating_add(1);

						self.Note(
							Some(Handle),
							Expected,
							LedgerKind::StaleRejected,
						);

						self.Publish();

						out.push(Event::StaleRejected {
							Handle,
							Expected,
							Current,
						});

						let _ = Reply
							.send(ForgetOutcome::Stale { Expected, Current });

						return;
					}
				}

				match self.Providers.remove(&Handle) {
					Some(Removed) => {
						let RemovedCount = Removed.Commands.len();

						self.NextGeneration =
							self.NextGeneration.saturating_add(1);

						self.Epoch = self.Epoch.saturating_add(1);

						self.Metrics.Forgotten = self
							.Metrics
							.Forgotten
							.saturating_add(RemovedCount as u64);

						self.Note(
							Some(Handle),
							Removed.Generation,
							LedgerKind::Forgotten { Removed:RemovedCount },
						);

						out.push(Event::Forgotten {
							Handle,

							Generation:Removed.Generation,

							Removed:RemovedCount,
						});

						self.Publish();

						let _ = Reply.send(ForgetOutcome::Cleared {
							Generation:Removed.Generation,

							Removed:RemovedCount,
						});
					},

					None => {
						self.Publish();

						let _ = Reply.send(ForgetOutcome::Absent);
					},
				}
			},

			Command::Snapshot { Reply } => {
				self.Metrics.Snapshots =
					self.Metrics.Snapshots.saturating_add(1);

				let Commands:Vec<Value> = self
					.Providers
					.values()
					.flat_map(|Provider| Provider.Commands.iter().cloned())
					.collect();

				let Count = Commands.len();

				self.Metrics.SnapshotCommands =
					self.Metrics.SnapshotCommands.saturating_add(Count as u64);

				self.Note(
					None,
					0,
					LedgerKind::SnapshotTaken { Commands:Count },
				);

				self.Publish();

				out.push(Event::SnapshotTaken { Commands:Count });

				let _ = Reply.send(Snapshot { Epoch:self.Epoch, Commands });
			},

			Command::Shutdown { Reply } => {
				if self.Closed {
					let _ = Reply.send(ShutdownOutcome::AlreadyClosed);

					return;
				}

				let Providers = self.Providers.len();

				let Commands:usize = self
					.Providers
					.values()
					.map(|Provider| Provider.Commands.len())
					.sum();

				self.Providers.clear();

				self.Closed = true;

				self.Epoch = self.Epoch.saturating_add(1);

				self.Metrics.Shutdowns =
					self.Metrics.Shutdowns.saturating_add(1);

				self.Note(
					None,
					0,
					LedgerKind::Shutdown { Providers, Commands },
				);

				self.Publish();

				out.push(Event::Shutdown { Providers, Commands });

				let _ =
					Reply.send(ShutdownOutcome::Closed { Providers, Commands });
			},
		}
	}
}
