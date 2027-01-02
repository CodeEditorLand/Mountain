//! # LibraryMountain::Binary::Host::DebugREPL::Callbacks: pending `eval` results
//!
//! ## Contract
//!
//! - `Register() -> u64`: reserves a pending slot for one eval request.
//! - `Complete(<ID>, Result<(Value, bool), String>)`: fills a pending slot with
//!   the page's `(value, undefined)` pair or its error text and wakes the
//!   waiter; unknown or already-cancelled ids are ignored.
//! - `Wait(<ID>, <Millis>) -> Option<Result<(Value, bool), String>>`: blocks
//!   until the page posts the result (`Some`) or the timeout elapses (`None`,
//!   slot removed).
//! - `Cancel(<ID>)`: removes a slot whose script could not be dispatched.
//!
//! ## Limits
//!
//! - In-memory only; a late callback after a timeout is ignored.
//! - No result is ever synthesised: a missing callback is reported as a timeout
//!   by the caller.

/// One pending eval slot: waiting, or holding the page's outcome.
enum Slot {
	Waiting,

	Done(Result<(Value, bool), String>),
}

/// Reserves a pending slot and returns its id.
pub fn Register() -> u64 {
	static Next: AtomicU64 = AtomicU64::new(1);

	let ID = Next.fetch_add(1, Ordering::Relaxed);

	let (Lock, _) = Store();

	Lock.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
		.insert(ID, Slot::Waiting);

	ID
}

/// Fills pending slot `ID` with the page's outcome and wakes the waiter.
pub fn Complete(ID: u64, Outcome: Result<(Value, bool), String>) {
	let (Lock, Signal) = Store();

	let mut Guard = M!(Locked(Lock));

	if let Some(Entry) = Guard.get_mut(&ID) {
		if matches!(Entry, Slot::Waiting) {
			*Entry = Slot::Done(Outcome);

			Signal.notify_all();
		}
	}
}

/// Removes slot `ID` without waiting (dispatch failed).
pub fn Cancel(ID: u64) {
	let (Lock, _) = Store();

	M!(Locked(Lock)).remove(&ID);
}

/// Waits for slot `ID` to complete, removing it either way.
pub fn Wait(ID: u64, Millis: u64) -> Option<Result<(Value, bool), String>> {
	let (Lock, Signal) = Store();

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline =
		Clock.Uptime().saturating_add(std::time::Duration::from_millis(Millis));

	let mut Guard = M!(Locked(Lock));

	loop {
		match Guard.get(&ID) {
			None => return None,

			Some(Slot::Done(_)) => {
				match Guard.remove(&ID) {
					Some(Slot::Done(Outcome)) => return Some(Outcome),

					_ => return None,
				}
			},

			Some(Slot::Waiting) => {},
		}

		let Now = Clock.Uptime();

		if Now >= Deadline {
			Guard.remove(&ID);

			return None;
		}

		let (Next, _) = Signal
			.wait_timeout(Guard, Deadline.saturating_sub(Now))
			.unwrap_or_else(|Each| Each.into_inner());

		Guard = Next;
	}
}

/// The pending-slot map and its completion signal.
fn Store() -> &'static (Mutex<BBTreeMap<u64, Slot>>, Condvar) {
	static Store: OnceLock<(Mutex<BBTreeMap<u64, Slot>>, Condvar)> =
		OnceLock::new();

	Store.get_or_init(|| (Mutex::new(BBTreeMap::new()), Condvar::new()))
}

use std::sync::{
	Condvar,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use serde_json::Value;
use bbtree::unsync::BBTreeMap;
