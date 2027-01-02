//! # LibraryMountain::IPC::NotificationProgress::Actor: single-owner notification/progress state machine
//!
//! ## Contract
//!
//! - `NotificationProgressActor` is the one owner of Mountain-side state for
//!   the `notification:showProgress` / `notification:updateProgress` /
//!   `notification:endProgress` channel family. It implements
//!   `Reactor::Actor::Reactor` with synchronous, non-blocking handlers: no I/O,
//!   no awaiting and no spawning happen inside `handle`.
//! - `Begin` expires overdue items first, then starts a new active item with a
//!   fresh generation and emits the begin event unchanged. Re-beginning an
//!   active id flushes its pending update and ends the old item first.
//! - `Update` for an active id merges into the pending update (increments sum,
//!   latest message wins) and arms exactly one coalescing timer through
//!   `Event::ArmFlush`. A later `Update` that matches the last emitted message
//!   with zero increment is suppressed as `Deduped`.
//! - `End` flushes any pending update first, then emits the end event. `Cancel`
//!   does the same with an `EmitKind::Cancelled` end event. `FlushDue` is the
//!   timer completion and ignores stale generations.
//! - Active items expire lazily past `Configuration::TtlMs` on the next command
//!   or timer completion; expiry emits the pending update (if any) and an end
//!   event, records an `Expired` history row and frees the item.
//! - `Update`/`End`/`Cancel` for an id the actor does not own return
//!   `Passthrough` without emitting, so the caller keeps the legacy inline emit
//!   path and no notification is lost.
//! - `Shutdown` clears every active item and refuses later writes.
//! - After each command the actor publishes a fresh immutable `Arc<Status>` to
//!   `Reactor::Latest`; readers never take the write gate.
//!
//! ## Limits
//!
//! - Payload shapes are exactly the legacy ones: begin `{ cancellable, id,
//!   title }`, update `{ id, increment, message }`, end `{ id }`.
//! - Expiry is lazy (no background sweep): an expired item is ended on the next
//!   command or timer completion. The active table is bounded by
//!   `Configuration::MaxActive` regardless.
//! - The actor does not send the extension-host `progress.cancel` notification;
//!   Sky owns that gesture. `Cancel` only settles Mountain's own state.

/// One coalesced update waiting for the flush timer or an end.
#[derive(Debug, Clone)]
struct PendingUpdate {
	/// Latest message reported in the pending window.
	Message: String,

	/// Sum of finite increments reported in the pending window.
	Increment: f64,
}

/// One active progress item owned by the actor.
struct ActiveItem {
	/// Generation minted when this item began.
	Generation: u64,

	/// Monotonic millisecond tick at which the item lazily expires.
	ExpiresAt: u64,

	/// Actor-local start order used for oldest-first eviction and status.
	StartedSeq: u64,

	/// Coalesced update waiting for the flush timer or an end.
	Pending: Option<PendingUpdate>,

	/// Whether a flush timer is currently armed for `Pending`.
	TimerArmed: bool,

	/// Last emitted update as `(message, increment)` for dedup.
	LastEmitted: Option<(String, f64)>,

	/// Total increment emitted so far.
	TotalIncrement: f64,
}

/// Single-owner actor for notification progress state.
pub struct NotificationProgressActor {
	/// Active items keyed by progress id.
	Active: BBTreeMap<String, ActiveItem>,

	/// Next generation minted for an active item.
	NextGeneration: u64,

	/// Monotonic start sequence.
	Sequence: u64,

	/// Saturating lifecycle counters.
	Metrics: Metrics,

	/// Bounded completed-item history ring, oldest first.
	History: VecDeque<HistoryEntry>,

	/// Clamped bounds and coalescing policy applied by this actor.
	Config: Configuration,

	/// Latest-value cell shared with the handle's status readers.
	Status: Latest<Arc<Status>>,

	/// Whether `Shutdown` has closed the actor to writes.
	Closed: bool,
}

impl NotificationProgressActor {
	/// Creates an actor with `Configuration` (non-duration ceilings clamped to
	/// at least one) publishing status to `Status`.
	pub fn new(Settings: Configuration, Status: Latest<Arc<Status>>) -> Self {
		Self {
			Active: BBTreeMap::new(),

			NextGeneration: 1,

			Sequence: 0,

			Metrics: Metrics::default(),

			History: VecDeque::new(),

			Config: Configuration {
				Window: Settings.Window,

				TtlMs: Settings.TtlMs,

				MaxActive: Settings.MaxActive.max(1),

				MaxHistory: Settings.MaxHistory.max(1),

				CommandCapacity: Settings.CommandCapacity.max(1),
			},

			Status,

			Closed: false,
		}
	}

	/// Publishes a fresh immutable snapshot of the owned state.
	fn Publish(&self) {
		let mut Items: Vec<(&String, &ActiveItem)> =
			self.Active.iter().collect();

		Items.sort_by_key(|(_, Item)| Item.StartedSeq);

		self.Status.publish(Arc::new(Status {
			Active: {
				let Eliminated: VecDeque<ActiveSummary> = Items
					.into_iter()
					.map(|(ID, Item)| {
						ActiveSummary {
							ID: ID.clone(),

							Generation: Item.Generation,

							Pending: Item.Pending.is_some(),

							TimerArmed: Item.TimerArmed,

							TotalIncrement: Item.TotalIncrement,
						}
					})
					.collect();

				Eliminated
			},

			History: self.History.clone(),

			Metrics: self.Metrics.clone(),

			Closed: self.Closed,

			LastSequence: self.Sequence,
		}));
	}

	/// Appends one bounded history row.
	fn Note_History(&mut self, Entry: HistoryEntry) {
		while self.History.len() >= self.Config.MaxHistory {
			self.History.pop_front();
		}

		self.History.push_back(Entry);
	}

	/// Emits one coalesced update payload and counts it.
	fn Push_Update(
		&mut self,

		ID: &str,

		Pending: &PendingUpdate,

		out: &mut Outbox<Event>,
	) {
		out.push(Event::Emit {
			Channel: SkyEvent::Enum::NotificationProgressUpdate.AsStr(),

			Payload: json!({
				"id": ID,
				"increment": Pending.Increment,
				"message": Pending.Message,
			}),

			Kind: EmitKind::Update,
		});

		self.Metrics.UpdatesEmitted =
			self.Metrics.UpdatesEmitted.saturating_add(1);
	}

	/// Emits one end payload for `ID`.
	fn Push_End(&mut self, ID: &str, Kind: EmitKind, out: &mut Outbox<Event>) {
		out.push(Event::Emit {
			Channel: SkyEvent::Enum::NotificationProgressEnd.AsStr(),

			Payload: json!({ "id": ID }),

			Kind,
		});
	}

	/// Ends every active item whose expiry horizon is at or before `Now`.
	fn Expire_Due(&mut self, Now: u64, out: &mut Outbox<Event>) {
		let Expired: Vec<String> = self
			.Active
			.iter()
			.filter(|(_, Item)| Item.ExpiresAt <= Now)
			.map(|(ID, _)| ID.clone())
			.collect();

		for ID in Expired {
			let Some(mut Item) = self.Active.remove(&ID) else {
				continue;
			};

			if let Some(Pending) = Item.Pending.take() {
				self.Push_Update(&ID, &Pending, out);
			}

			self.Metrics.Expired = self.Metrics.Expired.saturating_add(1);

			self.Push_End(&ID, EmitKind::Expired, out);

			self.Note_History(HistoryEntry {
				ID,

				Generation: Item.Generation,

				Kind: HistoryKind::Expired,

				At: Now,
			});
		}
	}

	/// Evicts the oldest active item to make room for a new one.
	fn Evict_Oldest(&mut self, Now: u64, out: &mut Outbox<Event>) -> bool {
		let Some(Oldest) = self
			.Active
			.iter()
			.min_by_key(|(_, Item)| Item.StartedSeq)
			.map(|(ID, _)| ID.clone())
		else {
			return false;
		};

		let Some(mut Item) = self.Active.remove(&Oldest) else {
			return false;
		};

		if let Some(Pending) = Item.Pending.take() {
			self.Push_Update(&Oldest, &Pending, out);
		}

		self.Metrics.Evicted = self.Metrics.Evicted.saturating_add(1);

		self.Push_End(&Oldest, EmitKind::Evicted, out);

		self.Note_History(HistoryEntry {
			ID: Oldest,

			Generation: Item.Generation,

			Kind: HistoryKind::Evicted,

			At: Now,
		});

		true
	}
}

impl Reactor for NotificationProgressActor {
	type Command = Command;

	type Event = Event;

	fn handle(
		&mut self,

		command: Self::Command,

		out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::Begin { ID, Title, Cancellable, Now, Reply } => {
				self.Expire_Due(Now, out);

				if self.Closed {
					self.Metrics.RefusedClosed =
						self.Metrics.RefusedClosed.saturating_add(1);

					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(BeginOutcome::Passthrough);

					return;
				}

				let mut Restarted = false;

				if let Some(mut Existing) = self.Active.remove(&ID) {
					if let Some(Pending) = Existing.Pending.take() {
						self.Push_Update(&ID, &Pending, out);
					}

					self.Push_End(&ID, EmitKind::End, out);

					self.Note_History(HistoryEntry {
						ID: ID.clone(),

						Generation: Existing.Generation,

						Kind: HistoryKind::Restarted,

						At: Now,
					});

					self.Metrics.Restarts =
						self.Metrics.Restarts.saturating_add(1);

					Restarted = true;
				}

				let mut Evicted = false;

				if self.Active.len() >= self.Config.MaxActive {
					Evicted = self.Evict_Oldest(Now, out);
				}

				self.Sequence = self.Sequence.saturating_add(1);

				let Generation = self.NextGeneration;

				self.NextGeneration = self.NextGeneration.saturating_add(1);

				self.Active.insert(
					ID.clone(),
					ActiveItem {
						Generation,

						ExpiresAt: Now.saturating_add(self.Config.TtlMs),

						StartedSeq: self.Sequence,

						Pending: None,

						TimerArmed: false,

						LastEmitted: None,

						TotalIncrement: 0.0,
					},
				);

				self.Metrics.Begins = self.Metrics.Begins.saturating_add(1);

				out.push(Event::Emit {
					Channel: SkyEvent::Enum::NotificationProgressBegin.AsStr(),

					Payload: json!({
						"cancellable": Cancellable,
						"id": ID,
						"title": Title,
					}),

					Kind: EmitKind::Begin,
				});

				self.Publish();

				// swallow-policy: justified: reply receiver already dropped is
				// an expected failure
				let _ = Reply.send(if Restarted {
					BeginOutcome::Restarted { Generation }
				} else {
					BeginOutcome::Started { Generation, Evicted }
				});
			},

			Command::Update { ID, Message, Increment, Now, Reply } => {
				self.Expire_Due(Now, out);

				if self.Closed {
					self.Metrics.RefusedClosed =
						self.Metrics.RefusedClosed.saturating_add(1);

					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(UpdateOutcome::Passthrough);

					return;
				}

				self.Metrics.Updates = self.Metrics.Updates.saturating_add(1);

				let Increment =
					if Increment.is_finite() { Increment } else { 0.0 };

				let Some(mut Item) = self.Active.remove(&ID) else {
					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(UpdateOutcome::Passthrough);

					return;
				};

				let Generation = Item.Generation;

				if let Some(Pending) = Item.Pending.as_mut() {
					Pending.Increment += Increment;

					Pending.Message = Message;

					self.Metrics.Merged = self.Metrics.Merged.saturating_add(1);

					self.Active.insert(ID, Item);

					self.Publish();

					let _ = Reply.send(UpdateOutcome::Merged { Generation });

					return;
				}

				if let Some((LastMessage, _)) = &Item.LastEmitted {
					if *LastMessage == Message && Increment == 0.0 {
						self.Metrics.Deduped =
							self.Metrics.Deduped.saturating_add(1);

						self.Active.insert(ID, Item);

						self.Publish();

						let _ =
							Reply.send(UpdateOutcome::Deduped { Generation });

						return;
					}
				}

				let Arm = !Item.TimerArmed;

				Item.Pending = Some(PendingUpdate { Message, Increment });

				if Arm {
					Item.TimerArmed = true;
				}

				self.Metrics.Queued = self.Metrics.Queued.saturating_add(1);

				self.Active.insert(ID.clone(), Item);

				if Arm {
					out.push(Event::ArmFlush {
						ID,

						Generation,

						After: self.Config.Window,
					});
				}

				self.Publish();

				let _ = Reply.send(UpdateOutcome::Queued { Generation });
			},

			Command::End { ID, Now, Reply } => {
				self.Expire_Due(Now, out);

				if self.Closed {
					self.Metrics.RefusedClosed =
						self.Metrics.RefusedClosed.saturating_add(1);

					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(EndOutcome::Passthrough);

					return;
				}

				let Some(mut Item) = self.Active.remove(&ID) else {
					self.Metrics.UnknownEnds =
						self.Metrics.UnknownEnds.saturating_add(1);

					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(EndOutcome::Passthrough);

					return;
				};

				let Generation = Item.Generation;

				let Flushed = if let Some(Pending) = Item.Pending.take() {
					self.Push_Update(&ID, &Pending, out);

					true
				} else {
					false
				};

				self.Metrics.Ends = self.Metrics.Ends.saturating_add(1);

				self.Push_End(&ID, EmitKind::End, out);

				self.Note_History(HistoryEntry {
					ID,

					Generation,

					Kind: HistoryKind::Ended,

					At: Now,
				});

				self.Publish();

				let _ = Reply.send(EndOutcome::Ended { Generation, Flushed });
			},

			Command::Cancel { ID, Now, Reply } => {
				self.Expire_Due(Now, out);

				if self.Closed {
					self.Metrics.RefusedClosed =
						self.Metrics.RefusedClosed.saturating_add(1);

					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(CancelOutcome::Passthrough);

					return;
				}

				let Some(mut Item) = self.Active.remove(&ID) else {
					self.Metrics.Passthrough =
						self.Metrics.Passthrough.saturating_add(1);

					self.Publish();

					let _ = Reply.send(CancelOutcome::Passthrough);

					return;
				};

				let Generation = Item.Generation;

				if let Some(Pending) = Item.Pending.take() {
					self.Push_Update(&ID, &Pending, out);
				}

				self.Metrics.Cancelled =
					self.Metrics.Cancelled.saturating_add(1);

				self.Push_End(&ID, EmitKind::Cancelled, out);

				self.Note_History(HistoryEntry {
					ID,

					Generation,

					Kind: HistoryKind::Cancelled,

					At: Now,
				});

				self.Publish();

				let _ = Reply.send(CancelOutcome::Cancelled { Generation });
			},

			Command::FlushDue { ID, Generation, Now } => {
				if self.Closed {
					self.Metrics.StaleFlushes =
						self.Metrics.StaleFlushes.saturating_add(1);

					self.Publish();

					return;
				}

				self.Expire_Due(Now, out);

				let Some(mut Item) = self.Active.remove(&ID) else {
					self.Metrics.StaleFlushes =
						self.Metrics.StaleFlushes.saturating_add(1);

					self.Publish();

					return;
				};

				if Item.Generation != Generation {
					self.Metrics.StaleFlushes =
						self.Metrics.StaleFlushes.saturating_add(1);

					self.Active.insert(ID, Item);

					self.Publish();

					return;
				}

				Item.TimerArmed = false;

				if let Some(Pending) = Item.Pending.take() {
					Item.TotalIncrement += Pending.Increment;

					Item.LastEmitted =
						Some((Pending.Message.clone(), Pending.Increment));

					self.Push_Update(&ID, &Pending, out);

					self.Metrics.Flushes =
						self.Metrics.Flushes.saturating_add(1);
				}

				self.Active.insert(ID, Item);

				self.Publish();
			},

			Command::Shutdown { Reply } => {
				if self.Closed {
					let _ = Reply.send(ShutdownOutcome::AlreadyClosed);

					return;
				}

				let Active = self.Active.len();

				let Pending = self
					.Active
					.values()
					.filter(|Item| Item.Pending.is_some())
					.count();

				self.Active.clear();

				self.Closed = true;

				self.Metrics.Shutdowns =
					self.Metrics.Shutdowns.saturating_add(1);

				self.Publish();

				out.push(Event::Shutdown { Active, Pending });

				let _ = Reply.send(ShutdownOutcome::Closed { Active, Pending });
			},
		}
	}
}

use std::{collections::VecDeque, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::json;
use Common::IPC::SkyEvent;
use bbtree::unsync::BBTreeMap;

use super::{
	Command::Command,
	Config::Configuration,
	Event::{EmitKind, Event},
	Outcome::{
		BeginOutcome,
		CancelOutcome,
		EndOutcome,
		ShutdownOutcome,
		UpdateOutcome,
	},
	Status::{ActiveSummary, HistoryEntry, HistoryKind, Metrics, Status},
};
