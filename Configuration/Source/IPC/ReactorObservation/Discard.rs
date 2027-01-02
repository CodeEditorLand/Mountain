//! # LibraryMountain::IPC::ReactorObservation::Discard: bounded explicit-discard records
//!
//! ## Contract
//!
//! - `Fn(command, reason)` records one explicit, intentional discard (for
//!   example a Shim swallow rule that answers `Discard::Ack`) in a bounded
//!   `Reactor::Coverage::GapRing` (capacity 64) keyed by command with route
//!   `Decision::Native` and the static rule `reason`.
//! - `Record::Discard` is the entry point call sites use; it delegates here.
//! - Only the command name (clipped to `COMMAND_LIMIT` bytes on a character
//!   boundary) and the static reason are retained; arguments, payloads and
//!   secrets are never inspected or stored.
//! - `Snapshot()` returns cumulative `total`, `evicted` and the retained
//!   `entries` oldest-first; `Reset()` replaces the ring, clearing retained
//!   entries and cumulative totals.
//! - Every lock recovers a poisoned guard; nothing panics on poisoning.
//!
//! ## Limits
//!
//! - In-process and non-durable; counts for evicted commands are lost while the
//!   scalar totals remain cumulative.
//! - Bounded to 64 distinct commands; recording never allocates unbounded
//!   memory and never changes the caller's `Discard::Ack`.

use std::{
	borrow::Cow,
	sync::{Mutex, MutexGuard, OnceLock},
};

use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::GapEntry::GapEntry;
use Reactor::Coverage::GapRing::GapRing;

/// Maximum distinct explicitly discarded commands retained by the ring.
pub const CAPACITY: usize = 64;

/// Maximum bytes retained for a discarded command name.
pub const COMMAND_LIMIT: usize = 160;

/// Static rule reason recorded for a Shim swallow-rule discard.
pub const SHIM_SWALLOWED_REASON: &str = "ShimSwallowed";

/// Process-wide bounded registry of explicitly discarded commands.
static GAPS: OnceLock<Mutex<GapRing>> = OnceLock::new();

/// Lock the discard gap ring, initializing it once and recovering poisoning.
fn Ring() -> MutexGuard<'static, GapRing> {
	GAPS.get_or_init(|| Mutex::new(GapRing::new(CAPACITY)))
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
}

/// Clip a command name to `COMMAND_LIMIT` bytes on a character boundary.
fn Clip(Command: &str) -> Cow<'_, str> {
	if Command.len() <= COMMAND_LIMIT {
		return Cow::Borrowed(Command);
	}

	let mut End = COMMAND_LIMIT;

	while End > 0 && !Command.is_char_boundary(End) {
		End -= 1;
	}

	Cow::Owned(format!("{}…", &Command[..End]))
}

/// Record one explicit discard keyed by command and static rule reason.
pub fn Fn(command: &str, reason: &'static str) {
	let _ = Ring().record(Clip(command).as_ref(), Decision::Native, reason);
}

/// Owned snapshot of explicit-discard accounting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscardReport {
	/// Cumulative explicit discards recorded.
	pub total: u64,

	/// Retained commands evicted at capacity.
	pub evicted: u64,

	/// Retained discard entries oldest-first (bounded to `CAPACITY`).
	pub entries: Vec<GapEntry>,
}

/// Snapshot cumulative discard totals and retained entries.
pub fn Snapshot() -> DiscardReport {
	let Ring = Ring();

	DiscardReport {
		total: Ring.total(),

		evicted: Ring.evicted(),

		entries: Ring.entries(),
	}
}

/// Replace the ring, clearing retained entries and cumulative totals.
pub(super) fn Reset() { *Ring() = GapRing::new(CAPACITY); }