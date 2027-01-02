//! # LibraryMountain::IPC::ReactorObservation::Attributes: bounded per-command observation attributes
//!
//! ## Contract
//!
//! - `Record(command, attributes)` stores the latest `SpanAttributes` for
//!   `command` in a bounded process-wide table (capacity 256 distinct
//!   commands), incrementing cumulative `total` on every observation and
//!   `evicted` when a retained command is displaced oldest-first.
//! - `Lookup(command)` returns the latest attributes for `command`, or `None`
//!   when it is not retained.
//! - `Snapshot()` returns `AttributesReport` with cumulative `total`,
//!   `evicted`, fixed `capacity` and retained `(command, attributes)` entries
//!   sorted by command name.
//! - `Reset()` replaces the table, clearing retained entries and cumulative
//!   counters.
//! - Only the command name and static routing metadata are stored; arguments,
//!   payloads, error text and secrets are never inspected or retained.
//! - Every lock recovers a poisoned guard; nothing panics on poisoning.
//!
//! ## Limits
//!
//! - In-process and non-durable; the table retains at most 256 commands, so a
//!   displaced command's attributes are no longer available to `Lookup`.
//! - The latest observation wins per command; history beyond the single latest
//!   entry is not retained (the routing ledger keeps cumulative counters).

use std::sync::{Mutex, MutexGuard, OnceLock};

use Reactor::Ring::Ring;

use super::SpanAttributes::SpanAttributes;

/// Maximum distinct commands retained by the attributes snapshot.
pub const CAPACITY: usize = 256;

/// Mutable state protected by the attributes mutex.
struct State {
	/// Retained command names oldest first.
	order: Ring<String>,

	/// Latest attributes per retained command.
	entries: BBTreeMap<String, SpanAttributes>,

	/// Cumulative observations recorded.
	total: u64,

	/// Retained commands displaced at capacity.
	evicted: u64,
}

impl State {
	/// Empty bounded state with the fixed capacity.
	fn New() -> Self {
		Self {
			order: Ring::new(CAPACITY),

			entries: BBTreeMap::new(),

			total: 0,

			evicted: 0,
		}
	}
}

/// Process-wide bounded attributes table.
static ATTRIBUTES: OnceLock<Mutex<State>> = OnceLock::new();

/// Lock the attributes table, initializing it once and recovering poisoning.
fn Lock() -> MutexGuard<'static, State> {
	ATTRIBUTES
		.get_or_init(|| Mutex::new(State::New()))
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
}

/// Record the latest structured attributes for one command.
pub(super) fn Record(Command: &str, Attributes: SpanAttributes) {
	let mut State = Lock();

	State.total += 1;

	if !State.entries.contains_key(Command) {
		if State.order.capacity() == 0 {
			State.evicted += 1;

			return;
		}

		if State.order.len() >= State.order.capacity() {
			if let Some(Evicted) = State.order.push(Command.to_string()) {
				State.entries.remove(&Evicted);

				State.evicted += 1;
			}
		} else {
			State.order.push(Command.to_string());
		}
	}

	State.entries.insert(Command.to_string(), Attributes);
}

/// Latest attributes retained for `Command`, if any.
pub(super) fn Lookup(Command: &str) -> Option<SpanAttributes> {
	Lock().entries.get(Command).copied()
}

/// Owned snapshot of the bounded structured observation attributes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributesReport {
	/// Cumulative observations recorded with structured attributes.
	pub total: u64,

	/// Retained commands displaced at capacity.
	pub evicted: u64,

	/// Fixed maximum number of retained commands.
	pub capacity: usize,

	/// Latest attributes per retained command, sorted by command name.
	pub entries: Vec<(String, SpanAttributes)>,
}

/// Snapshot cumulative counters and retained per-command attributes.
pub fn Snapshot() -> AttributesReport {
	let State = Lock();

	let mut Entries: Vec<(String, SpanAttributes)> = State
		.entries
		.iter()
		.map(|(Command, Attributes)| (Command.clone(), *Attributes))
		.collect();

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	AttributesReport {
		total: State.total,

		evicted: State.evicted,

		capacity: State.order.capacity(),

		entries: Entries,
	}
}

/// Replace the table, clearing retained entries and cumulative counters.
pub(super) fn Reset() { *Lock() = State::New(); }

use bbtree::unsync::BBTreeMap;