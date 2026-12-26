//! # LibraryMountain::Binary::Host::DebugREPL::Callbacks: pending `eval` results
//!
//! ## Contract
//!
//! - `Register() -> u64`: reserves a pending slot for one eval request.
//! - `Complete(<Id>, Result<(Value, bool), String>)`: fills a pending slot with
//!   the page's `(value, undefined)` pair or its error text and wakes the
//!   waiter; unknown or already-cancelled ids are ignored.
//! - `Wait(<Id>, <Millis>) -> Option<Result<(Value, bool), String>>`: blocks
//!   until the page posts the result (`Some`) or the timeout elapses (`None`,
//!   slot removed).
//! - `Cancel(<Id>)`: removes a slot whose script could not be dispatched.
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

	static Next:AtomicU64 = AtomicU64::new(1);

	let Id = Next.fetch_add(1, Ordering::Relaxed);

	let (Lock, _) = Store();

	Lock.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.insert(Id, Slot::Waiting);

	Id
}

/// Fills pending slot `Id` with the page's outcome and wakes the waiter.
pub fn Complete(Id:u64, Outcome:Result<(Value, bool), String>) {

	let (Lock, Signal) = Store();

	let mut Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	if let Some(Entry) = Guard.get_mut(&Id) {
		if matches!(Entry, Slot::Waiting) {
			*Entry = Slot::Done(Outcome);

			Signal.notify_all();
		}
	}
}

/// Removes slot `Id` without waiting (dispatch failed).
pub fn Cancel(Id:u64) {

	let (Lock, _) = Store();

	Lock.lock().unwrap_or_else(|Each| Each.into_inner()).remove(&Id);
}

/// Waits for slot `Id` to complete, removing it either way.
pub fn Wait(Id:u64, Millis:u64) -> Option<Result<(Value, bool), String>> {

	let (Lock, Signal) = Store();

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_millis(Millis);

	let mut Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	loop {
		match Guard.get(&Id) {
			None => return None,

			Some(Slot::Done(_)) => {
				match Guard.remove(&Id) {
					Some(Slot::Done(Outcome)) => return Some(Outcome),

					_ => return None,
				}
			},

			Some(Slot::Waiting) => {},
		}

		let Now = std::time::Instant::now();

		if Now >= Deadline {
			Guard.remove(&Id);

			return None;
		}

		let (Next, _) = Signal
			.wait_timeout(Guard, Deadline - Now)
			.unwrap_or_else(|Each| Each.into_inner());

		Guard = Next;
	}
}

/// The pending-slot map and its completion signal.
fn Store() -> &'static (Mutex<HashMap<u64, Slot>>, Condvar) {

	static Store:OnceLock<(Mutex<HashMap<u64, Slot>>, Condvar)> =
		OnceLock::new();

	Store.get_or_init(|| (Mutex::new(HashMap::new()), Condvar::new()))
}

use std::{
	collections::HashMap,
	sync::{
		Condvar,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use serde_json::Value;
