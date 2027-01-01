//! # LibraryMountain::IPC::DevLog::Dedup::DedupState: consecutive-duplicate suppression
//!
//! ## Contract
//!
//! - `Const`: the single `Mutex<Record::DedupStateRecordRow>` slot `dev_log!`
//!   locks; holds the last logged key and its repeat count.
//! - `MUST` keep only the most recent key so identical consecutive lines
//!   collapse to one line plus a `(xN)` tail when the key changes or
//!   `FlushDedup::Fn` runs.
//! - Refuses a stale repeat when `LastKey` differs from the new key (mechanism:
//!   equality check in `dev_log!` resets `Count` to 1).
//!
//! ## Limits
//!
//! - Suppression is consecutive only; non-adjacent repeats are not tracked.
//! - The state is never cleared except by a key change or `FlushDedup::Fn`.
//! Implementation detail: `Const` is the one slot the macro locks; it is read
//! by `dev_log!` alone.

pub mod Record {
	//! # LibraryMountain::IPC::DevLog::Dedup::DedupState::Record: one suppression slot
	//!
	//! ## Contract
	//!
	//! - `DedupStateRecordRow`: the last logged key and its consecutive repeat
	//!   count.
	//!
	//! ## Limits
	//!
	//! - Holds only the most recent key; suppression is consecutive, not
	//!   global.

	/// One dedup slot: last key plus its repeat count.
	pub struct DedupStateRecordRow {
		/// Last logged dedup key.
		pub LastKey: String,

		/// Number of consecutive occurrences of `LastKey`.
		pub Count: u64,
	}
}

/// Shared dedup state locked by `dev_log!` and flushed by `FlushDedup`.
pub static Const: Mutex<Record::DedupStateRecordRow> =
	Mutex::new(Record::DedupStateRecordRow {
		Count: 0,
		LastKey: String::new(),
	});

use std::sync::Mutex;
