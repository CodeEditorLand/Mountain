//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event: snapshots, ledger and completion events
//!
//! ## Contract
//!
//! - `CompletionEvent` is the typed event routed to the proactor sink and the
//!   bounded completion broadcast channel: one per terminal settlement, plus
//!   one per stale completion dropped by the owner.
//! - `LedgerEntry` is one bounded ring record of a settlement or stale drop,
//!   with the logical `FlightKey`, the generational `RequestKey`, outcome
//!   label, stage, waiter count and bounded detail.
//! - `Snapshot` is the immutable `Latest<Arc<Snapshot>>` view published after
//!   every state transition: sequence number, active and queued flight views,
//!   pool counts, closed flag and the last settlement.
//! - `FlightView` exposes one flight's logical key, stage, current request key,
//!   waiter count, coalesced duplicate count and cancellation flag.
//!
//! ## Limits
//!
//! - Snapshots coalesce in `Latest`; a slow observer can miss intermediate
//!   stages (for example `Preparing` on a flight that commits immediately). The
//!   ledger and counters remain cumulative.
//! - `Detail` is bounded to the 240 characters produced by `Outcome::Detail`;
//!   the ledger ring evicts oldest entries when full and the eviction is
//!   counted as `ledger_dropped`.

/// One completion observed at the proactor sink or broadcast channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionEvent {
	/// Generational operation key that settled, when one existed.
	pub key: Option<RequestKey>,

	/// Logical flight key, when the settlement belonged to a known flight.
	pub flight: Option<FlightKey>,

	/// Settlement label.
	pub outcome: OutcomeLabel,

	/// Stage the flight was in when it settled (`Settled` for stale drops).
	pub stage: Stage,

	/// Number of callers attached to the flight when it settled.
	pub waiters: usize,

	/// Bounded error/refusal detail, when any.
	pub detail: Option<String>,
}

/// One bounded ledger record of a settlement or stale completion drop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
	/// Logical flight key, when known.
	pub key: Option<FlightKey>,

	/// Generational request key that settled, when one existed.
	pub request: Option<RequestKey>,

	/// Settlement label.
	pub outcome: OutcomeLabel,

	/// Stage the flight was in when it settled.
	pub stage: Stage,

	/// Number of callers attached to the flight when it settled.
	pub waiters: usize,

	/// Bounded error/refusal detail, when any.
	pub detail: Option<String>,
}

/// Last settlement recorded in the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastSettlement {
	/// Logical flight key that settled.
	pub flight: FlightKey,

	/// Settlement label.
	pub outcome: OutcomeLabel,

	/// Stage the flight was in when it settled.
	pub stage: Stage,

	/// Bounded error/refusal detail, when any.
	pub detail: Option<String>,
}

/// Observable view of one active or queued flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlightView {
	/// Logical single-flight key.
	pub key: FlightKey,

	/// Current lifecycle stage.
	pub stage: Stage,

	/// Generational key of the live operation, when admitted.
	pub request: Option<RequestKey>,

	/// Number of callers awaiting this flight.
	pub waiters: usize,

	/// Number of duplicate callers coalesced onto this flight after the first.
	pub coalesced: u64,

	/// Whether cancellation was requested while the prepare stage was live.
	pub cancel_requested: bool,
}

/// Point-in-time immutable snapshot of the proactor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	/// Monotonic publish sequence; increases on every state transition.
	pub sequence: u64,

	/// Active flights (preparing or committing), ordered by logical key.
	pub active: Vec<FlightView>,

	/// Queued flights in FIFO admission order.
	pub queued: Vec<FlightView>,

	/// Number of prepare/download operations currently holding a permit.
	pub active_prepares: usize,

	/// Number of non-cancellable commit operations currently holding a permit.
	pub active_commits: usize,

	/// Whether the runtime has been shut down.
	pub closed: bool,

	/// Most recent settlement, when any.
	pub last: Option<LastSettlement>,
}

use Reactor::RequestSlab::RequestKey;

use super::{
	Key::FlightKey,
	Outcome::{OutcomeLabel, Stage},
};
