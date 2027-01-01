//! # LibraryMountain::RunTime::Lifecycle::Record: one appended transition record
//!
//! ## Contract
//!
//! - `Record` is appended to the bounded machine history for every accepted
//!   `Begin`, `Complete` or `Fail`.
//! - `Sequence` is monotonic across generations; `Generation` is the run the
//!   transition belongs to; `From`/`To` are the states before and after.
//!
//! ## Limits
//!
//! - Records are in-memory only and bounded by `HISTORY_CAPACITY`.

/// One accepted lifecycle transition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	/// Monotonic sequence across every run of one machine.
	pub Sequence: u64,

	/// Generation the transition belongs to.
	pub Generation: u64,

	/// Flow the machine owns.
	pub Flow: Flow,

	/// State before the transition.
	pub From: State,

	/// State after the transition.
	pub To: State,

	/// Event that produced the transition.
	pub Event: Event,
}

use super::{Event, Flow, State};
