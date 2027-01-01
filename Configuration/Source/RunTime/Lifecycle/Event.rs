//! # LibraryMountain::RunTime::Lifecycle::Event: typed lifecycle events
//!
//! ## Contract
//!
//! - `Event::Begin` starts a new generation from `Idle`, `Ready` or `Failed`.
//! - `Event::Complete { Generation, Phase }` advances only the current planned
//!   phase of the supplied generation.
//! - `Event::Fail { Generation, Phase, Reason }` settles the current planned
//!   phase as terminal `Failed`.
//!
//! ## Limits
//!
//! - Events are pure values; `Machine::Apply` is the only transition owner.

/// One typed lifecycle event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
	/// Begin a new generation at the first planned phase.
	Begin,

	/// Complete the current planned phase of `Generation`.
	Complete {
		/// Generation that the caller observed at `Begin`.
		Generation: u64,

		/// Phase the caller believes it is completing.
		Phase: Phase,
	},

	/// Fail the current planned phase of `Generation`.
	Fail {
		/// Generation that the caller observed at `Begin`.
		Generation: u64,

		/// Phase the caller believes is failing.
		Phase: Phase,

		/// Human-readable failure reason recorded on the run.
		Reason: String,
	},
}

impl Event {
	/// Stable event label used in logs and records.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Begin => "begin",

			Self::Complete { .. } => "complete",

			Self::Fail { .. } => "fail",
		}
	}
}

use super::Phase;
