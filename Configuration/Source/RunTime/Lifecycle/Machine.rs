//! # LibraryMountain::RunTime::Lifecycle::Machine: pure ordered lifecycle state machine
//!
//! ## Contract
//!
//! - `Machine::New(Flow)` starts in `Idle` with generation `0`.
//! - `Begin` starts a new generation at the first phase of `Flow::Phases`; it
//!   is refused while a run is active and allowed again from terminal
//!   `Ready`/`Failed`, resetting `Completed` and `Failure`.
//! - `Complete(Generation, Phase)` advances only the current planned phase of
//!   the current generation. A wrong generation is `Stale_Generation`; a wrong
//!   phase is `Phase_Mismatch`; a terminal state is `Already_Terminal`; before
//!   `Begin` it is `Not_Active`. Completing the last planned phase settles
//!   `Ready`.
//! - `Fail(Generation, Phase, Reason)` settles the current planned phase as
//!   terminal `Failed` with the reason recorded.
//! - Every accepted event appends one `Record` to a bounded history
//!   (`HISTORY_CAPACITY`); the oldest record is dropped when the bound is
//!   exceeded. `Sequence` is monotonic across generations.
//! - `Apply(Event)` dispatches the typed events; `Snapshot()` returns an
//!   immutable view.
//!
//! ## Limits
//!
//! - In-memory only; a process restart starts at `Idle` generation `0`.
//! - No async work or clock: the flow orchestrators perform effects around the
//!   transitions.

/// Maximum retained transition records per machine.
pub const HISTORY_CAPACITY: usize = 64;

/// Pure ordered reload/restart lifecycle state machine.
pub struct Machine {
	/// Flow owned by this machine.
	Flow: Flow,

	/// Current state.
	State: State,

	/// Current or last run generation.
	Generation: u64,

	/// Phases completed in the current generation.
	Completed: Vec<Phase>,

	/// Failure reason when the current generation settled as `Failed`.
	Failure: Option<String>,

	/// Bounded transition history.
	History: VecDeque<Record>,

	/// Last assigned history sequence.
	Sequence: u64,
}

impl Machine {
	/// Creates an idle machine for `Flow` at generation `0`.
	pub fn New(Flow: Flow) -> Self {
		Self {
			Flow,

			State: State::Idle,

			Generation: 0,

			Completed: Vec::new(),

			Failure: None,

			History: VecDeque::new(),

			Sequence: 0,
		}
	}

	/// Flow owned by this machine.
	pub fn Flow(&self) -> Flow { self.Flow }

	/// Current state.
	pub fn State(&self) -> State { self.State }

	/// Current active phase, if any.
	pub fn Phase(&self) -> Option<Phase> { self.State.Phase() }

	/// Current or last run generation.
	pub fn Generation(&self) -> u64 { self.Generation }

	/// Ordered phases planned for the flow.
	pub fn Planned(&self) -> &'static [Phase] { self.Flow.Phases() }

	/// Phases completed in the current generation.
	pub fn Completed(&self) -> &[Phase] { &self.Completed }

	/// Failure reason when the current generation settled as `Failed`.
	pub fn Failure(&self) -> Option<&str> { self.Failure.as_deref() }

	/// Last assigned history sequence.
	pub fn Sequence(&self) -> u64 { self.Sequence }

	/// Retained transition history, oldest first.
	pub fn History(&self) -> Vec<Record> {
		self.History.iter().cloned().collect()
	}

	/// Immutable view of this machine.
	pub fn Snapshot(&self) -> Snapshot {
		Snapshot {
			Flow: self.Flow,

			State: self.State,

			Generation: self.Generation,

			Planned: self.Flow.Phases().to_vec(),

			Completed: self.Completed.clone(),

			Failure: self.Failure.clone(),

			Sequence: self.Sequence,

			History: self.History.len(),
		}
	}

	/// Starts a new generation at the first planned phase.
	pub fn Begin(&mut self) -> Result<Record, Refusal> {
		if self.State.Is_Active() {
			return Err(Refusal::Already_Active);
		}

		let Planned = self.Flow.Phases();

		let Some(First) = Planned.first().copied() else {
			return Err(Refusal::Empty_Plan { Flow: self.Flow });
		};

		let From = self.State;

		self.Generation = self.Generation.wrapping_add(1);

		self.State = State::Active(First);

		self.Completed.clear();

		self.Failure = None;

		let To = self.State;

		Ok(self.Push(Record {
			Sequence: 0,

			Generation: self.Generation,

			Flow: self.Flow,

			From,

			To,

			Event: Event::Begin,
		}))
	}

	/// Completes the current planned phase of `Generation`.
	pub fn Complete(
		&mut self,

		Generation: u64,

		Phase: Phase,
	) -> Result<Record, Refusal> {
		let From = self.State;

		if matches!(From, State::Idle) {
			return Err(Refusal::Not_Active);
		}

		if Generation != self.Generation {
			return Err(Refusal::Stale_Generation {
				Supplied: Generation,

				Current: self.Generation,
			});
		}

		let Current = match From {
			State::Active(Current) => Current,

			State::Ready | State::Failed => {
				return Err(Refusal::Already_Terminal);
			},

			State::Idle => return Err(Refusal::Not_Active),
		};

		if Current != Phase {
			return Err(Refusal::Phase_Mismatch {
				Expected: Current,

				Received: Phase,
			});
		}

		let Planned = self.Flow.Phases();

		let Position = Planned
			.iter()
			.position(|Candidate| *Candidate == Phase)
			.ok_or(Refusal::Phase_Not_Planned { Flow: self.Flow, Phase })?;

		self.Completed.push(Phase);

		let To = match Planned.get(Position + 1) {
			Some(Next) => State::Active(*Next),

			None => State::Ready,
		};

		self.State = To;

		Ok(self.Push(Record {
			Sequence: 0,

			Generation: self.Generation,

			Flow: self.Flow,

			From,

			To,

			Event: Event::Complete { Generation: self.Generation, Phase },
		}))
	}

	/// Fails the current planned phase of `Generation` with `Reason`.
	pub fn Fail(
		&mut self,

		Generation: u64,

		Phase: Phase,

		Reason: impl Into<String>,
	) -> Result<Record, Refusal> {
		let From = self.State;

		if matches!(From, State::Idle) {
			return Err(Refusal::Not_Active);
		}

		if Generation != self.Generation {
			return Err(Refusal::Stale_Generation {
				Supplied: Generation,

				Current: self.Generation,
			});
		}

		let Current = match From {
			State::Active(Current) => Current,

			State::Ready | State::Failed => {
				return Err(Refusal::Already_Terminal);
			},

			State::Idle => return Err(Refusal::Not_Active),
		};

		if Current != Phase {
			return Err(Refusal::Phase_Mismatch {
				Expected: Current,

				Received: Phase,
			});
		}

		let Reason = Reason.into();

		self.Failure = Some(Reason.clone());

		self.State = State::Failed;

		Ok(self.Push(Record {
			Sequence: 0,

			Generation: self.Generation,

			Flow: self.Flow,

			From,

			To: self.State,

			Event: Event::Fail { Generation: self.Generation, Phase, Reason },
		}))
	}

	/// Applies one typed event.
	pub fn Apply(&mut self, Event: Event) -> Result<Record, Refusal> {
		match Event {
			Event::Begin => self.Begin(),

			Event::Complete { Generation, Phase } => {
				self.Complete(Generation, Phase)
			},

			Event::Fail { Generation, Phase, Reason } => {
				self.Fail(Generation, Phase, Reason)
			},
		}
	}

	/// Appends one record with the next sequence and keeps history bounded.
	fn Push(&mut self, mut Record: Record) -> Record {
		self.Sequence = self.Sequence.wrapping_add(1);

		Record.Sequence = self.Sequence;

		self.History.push_back(Record.clone());

		while self.History.len() > HISTORY_CAPACITY {
			self.History.pop_front();
		}

		Record
	}
}

use std::collections::VecDeque;

use super::{Event, Flow, Phase, Record, Refusal, Snapshot, State};
