//! # LibraryMountain::RunTime::Lifecycle::Run: generation-bound lifecycle driver
//!
//! ## Contract
//!
//! - `Run::Begin(Flow)` creates one `Machine`, applies `Begin` and captures the
//!   new generation so call sites cannot forget or forge the fence.
//! - `Complete(Phase)` and `Fail(Phase, Reason)` forward to the machine with
//!   the captured generation; `Snapshot()` returns the immutable view.
//!
//! ## Limits
//!
//! - One `Run` owns one machine and one generation; a new generation is a new
//!   `Run::Begin` or a direct `Machine::Begin`.

/// Generation-bound driver over one lifecycle `Machine`.
pub struct Run {
	/// Pure transition owner.
	Machine: Machine,

	/// Generation captured from `Begin`.
	Generation: u64,
}

impl Run {
	/// Begins a new lifecycle run for `Flow`.
	pub fn Begin(Flow: Flow) -> Result<Self, Refusal> {
		let mut Machine = Machine::New(Flow);

		let Record = Machine.Begin()?;

		Ok(Self { Machine, Generation: Record.Generation })
	}

	/// Flow owned by the run.
	pub fn Flow(&self) -> Flow { self.Machine.Flow() }

	/// Current active phase, if any.
	pub fn Phase(&self) -> Option<Phase> { self.Machine.Phase() }

	/// Generation captured at `Begin`.
	pub fn Generation(&self) -> u64 { self.Generation }

	/// Completes the current planned phase.
	pub fn Complete(&mut self, Phase: Phase) -> Result<Record, Refusal> {
		self.Machine.Complete(self.Generation, Phase)
	}

	/// Fails the current planned phase.
	pub fn Fail(
		&mut self,

		Phase: Phase,

		Reason: impl Into<String>,
	) -> Result<Record, Refusal> {
		self.Machine.Fail(self.Generation, Phase, Reason)
	}

	/// Immutable view of the underlying machine.
	pub fn Snapshot(&self) -> Snapshot { self.Machine.Snapshot() }

	/// Borrows the underlying machine.
	pub fn Machine(&self) -> &Machine { &self.Machine }
}

use super::{Flow, Machine, Phase, Record, Refusal, Snapshot};
