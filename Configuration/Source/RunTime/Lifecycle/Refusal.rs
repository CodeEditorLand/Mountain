//! # LibraryMountain::RunTime::Lifecycle::Refusal: typed refusal for illegal lifecycle transitions
//!
//! ## Contract
//!
//! - `Refusal` is the closed vocabulary for a rejected lifecycle event:
//!   `Already_Active`, `Not_Active`, `Already_Terminal`, `Empty_Plan`,
//!   `Phase_Mismatch`, `Phase_Not_Planned` and `Stale_Generation`.
//! - A refusal never mutates the machine; the caller maps it to its existing
//!   error/log contract.
//!
//! ## Limits
//!
//! - `Display` is for logs and error descriptions, not a wire contract.

/// Why a lifecycle event was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {

	/// `Begin` was applied while a run is already active.
	Already_Active,

	/// A transition was applied before `Begin`.
	Not_Active,

	/// A transition was applied after the run reached `Ready` or `Failed`.
	Already_Terminal,

	/// The flow has no planned phases (static policy error).
	Empty_Plan {
		/// Flow whose plan is empty.
		Flow:Flow,
	},

	/// The event named a phase other than the current planned phase.
	Phase_Mismatch {
		/// Phase the machine currently expects.
		Expected:Phase,

		/// Phase the event supplied.
		Received:Phase,
	},

	/// The flow plan does not contain the supplied phase.
	Phase_Not_Planned {
		/// Flow whose plan was consulted.
		Flow:Flow,

		/// Phase not present in the flow plan.
		Phase:Phase,
	},

	/// The event carried a generation other than the machine's current one.
	Stale_Generation {
		/// Generation the caller supplied.
		Supplied:u64,

		/// Generation the machine currently owns.
		Current:u64,
	},
}

impl std::fmt::Display for Refusal {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Already_Active => {
				write!(Formatter, "lifecycle is already active")
			},

			Self::Not_Active => write!(Formatter, "lifecycle has not begun"),

			Self::Already_Terminal => {
				write!(Formatter, "lifecycle is already terminal")
			},

			Self::Empty_Plan { Flow } => {
				write!(Formatter, "flow {} has no planned phases", Flow.Label())
			},

			Self::Phase_Mismatch { Expected, Received } => {
				write!(
					Formatter,

					"phase mismatch: expected {}, received {}",

					Expected.Label(),

					Received.Label()
				)
			},

			Self::Phase_Not_Planned { Flow, Phase } => {
				write!(
					Formatter,

					"phase {} is not planned for flow {}",

					Phase.Label(),

					Flow.Label()
				)
			},

			Self::Stale_Generation { Supplied, Current } => {
				write!(
					Formatter,

					"stale lifecycle generation {Supplied} (current {Current})"
				)
			},
		}
	}
}

impl std::error::Error for Refusal {}

use super::{Flow, Phase};
