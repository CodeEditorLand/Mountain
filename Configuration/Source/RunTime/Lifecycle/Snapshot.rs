//! # LibraryMountain::RunTime::Lifecycle::Snapshot: immutable lifecycle view
//!
//! ## Contract
//!
//! - `Snapshot` is a cloned read view of one machine: flow, state, generation,
//!   planned and completed phases, failure reason, sequence and bounded history
//!   length.
//!
//! ## Limits
//!
//! - Not a lock; callers take it from `Machine::Snapshot` at one instant.

/// Immutable view of one lifecycle machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	/// Flow the machine owns.
	pub Flow: Flow,

	/// Current state.
	pub State: State,

	/// Current or last run generation.
	pub Generation: u64,

	/// Ordered phases planned for the flow.
	pub Planned: Vec<Phase>,

	/// Phases completed in the current generation.
	pub Completed: Vec<Phase>,

	/// Failure reason when the run settled as `Failed`.
	pub Failure: Option<String>,

	/// Last assigned history sequence.
	pub Sequence: u64,

	/// Number of retained history records.
	pub History: usize,
}

use super::{Flow, Phase, State};
