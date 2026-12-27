//! # CreateEffectForRequest::SCM::Replay::Limits: bounds for the retained SCM replay actor
//!
//! ## Contract
//!
//! - `Default::default()` matches the legacy per-provider ceiling
//!   (`super::MaxRetained`, 4096 commands) and adds bounded provider-table,
//!   ledger and mailbox ceilings.
//! - Every ceiling is clamped to at least one by `ScmReplayActor::new`.
//!
//! ## Limits
//!
//! - Pure value type: it carries no state and performs no I/O.

/// Bounds applied by `ScmReplayActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
	/// Maximum retained commands per provider handle.
	pub MaxRetained:usize,

	/// Maximum number of provider handles tracked at once.
	pub MaxProviders:usize,

	/// Maximum entries kept in the recent-outcome ledger.
	pub MaxLedger:usize,

	/// Bounded command mailbox capacity used by `Handle`.
	pub CommandCapacity:usize,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			MaxRetained:super::super::MaxRetained,

			MaxProviders:256,

			MaxLedger:64,

			CommandCapacity:256,
		}
	}
}
