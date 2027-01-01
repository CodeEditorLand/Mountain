//! # LibraryMountain::IPC::Cancellation::State::Target: cancel action target
//!
//! ## Contract
//!
//! - `Enum`: what a `Cancel` envelope can act on. The id is the *internal* id
//!   the family's own cancel verb already takes, not the correlation id:
//!   `Search(u64)`, `Git(String)` or `Unbound`.
//!
//! ## Limits
//!
//! - `Unbound` records the cancel without a cooperative stop.

/// What a `Cancel` envelope can act on. The id is the *internal* id the
/// family's own cancel verb already takes, not the correlation id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {

	/// `search:cancel(searchID)` - flips the cooperative flag the ripgrep walk
	/// polls per entry and aborts the spawned search task.
	Search(u64),

	/// `git:cancel(operationID)` - looks the pid up in the shared PID store and
	/// SIGTERMs it (or `taskkill /T /F` on Windows).
	Git(String),

	/// Registered, but the handler has no cooperative stop: the cancel is
	/// recorded and lands when the handler returns.
	Unbound,
}
