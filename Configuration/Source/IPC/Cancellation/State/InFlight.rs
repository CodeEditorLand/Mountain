//! # LibraryMountain::IPC::Cancellation::State::InFlight: admitted request record
//!
//! ## Contract
//!
//! - `Struct { Command, Channel, Cancelled, Bound }`: one admitted request,
//!   keyed by correlation id.
//!
//! ## Limits
//!
//! - Plain data: the registry guards lifetime; `Bound` starts as `Unbound`.
//! - `Sequence` and `AdmittedAt` are recorded on every admission; under
//!   `ReactorBestEffort` they order bounded stale/oldest eviction at the
//!   ceiling (`State::Eviction`).

/// One admitted request, keyed by correlation id.
pub struct StateInFlight {
	/// Wire method that produced the request, kept for the cancel log line.
	pub Command: String,

	/// Session the id belongs to (`wind` / `sky`), derived from the id prefix
	/// the sender mints. Empty when the id does not carry a recognised prefix;
	/// an empty channel degrades the envelope's channel guard to id-only.
	pub Channel: String,

	/// Cancelled by [`super::Consume::Fn`] before it fires the family verb,
	/// so a handler that polls the token sees the cancel even when the verb
	/// is a no-op. One `Hosted::Time::Scope::Scope` handle, not a private flag.
	pub Cancelled: Cancellation,

	/// Filled by [`super::BindCurrent::Fn`] once the handler mints its
	/// internal id.
	pub Bound: Arc<Mutex<Target::Enum>>,

	/// Monotonic admission order assigned by `Admit::Fn`; under
	/// `ReactorBestEffort` the oldest live entries are evicted first.
	pub Sequence: u64,

	/// Wall-clock epoch milliseconds when the request was admitted; under
	/// `ReactorBestEffort` an entry older than `InflightLimit::StaleAfter` is
	/// reclaimed as a lost settle.
	pub AdmittedAt: u64,
}

use std::sync::{Arc, Mutex};

use Hosted::Time::Scope::Scope as Cancellation;

use super::Target;
