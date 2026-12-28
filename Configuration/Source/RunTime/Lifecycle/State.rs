//! # LibraryMountain::RunTime::Lifecycle::State: lifecycle run state
//!
//! ## Contract
//!
//! - `State::{Idle, Active(Phase), Ready, Failed}` are mutually exclusive.
//!   `Idle` is before `Begin`; `Active` is the current planned phase; `Ready`
//!   and `Failed` are terminal.
//! - `State::Phase` exposes the active phase, `State::Is_Terminal` reports the
//!   terminal states and `State::Label` is the stable record label.
//!
//! ## Limits
//!
//! - Pure value; the owning `Machine` is the only writer.

/// One lifecycle run state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {

	/// No run has begun yet (or the previous run is terminal and a new `Begin`
	/// has not been applied).
	Idle,

	/// A run is active at the current canonical phase.
	Active(Phase),

	/// Every planned phase completed.
	Ready,

	/// The run settled with a typed failure reason.
	Failed,
}

impl State {

	/// Reports whether the run is in a terminal state.
	pub const fn Is_Terminal(&self) -> bool {
		matches!(self, Self::Ready | Self::Failed)
	}

	/// Reports whether a phase is active.
	pub const fn Is_Active(&self) -> bool { matches!(self, Self::Active(_)) }

	/// Returns the active phase, if any.
	pub const fn Phase(&self) -> Option<Phase> {
		match self {
			Self::Active(Current) => Some(*Current),

			_ => None,
		}
	}

	/// Stable label used in logs and records.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::Idle => "idle",

			Self::Active(_) => "active",

			Self::Ready => "ready",

			Self::Failed => "failed",
		}
	}
}

use super::Phase;
