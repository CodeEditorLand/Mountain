//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionLock::Table: process-wide
//! extension-lock table
//!
//! ## Contract
//!
//! - `Map() -> &'static Mutex<HashMap<String, ExtensionState>>`: returns the
//!   process-wide table, creating it on first call.
//! - `GrantNext(State:&mut ExtensionState)`: pops waiters until one receives
//!   the wake-up, sets `Held` to that waiter's `RequestID` and returns; with no
//!   live waiter it clears `Held`.
//! - `DropState(Entries:&mut HashMap<String, ExtensionState>,
//!   ExtensionID:&str)`: removes `ExtensionID`'s entry when `Held` is `None`
//!   and `Waiters` is empty.
//! - `MUST NOT` grant a waiter whose receiver was dropped (mechanism: `match`
//!   on `Sender::send`).
//!
//! ## Limits
//!
//! - The table is in-process only: locks do not survive a restart and are not
//!   visible to another process.
//! - `GrantNext` does not check that the extension id exists and leaves `Held`
//!   as `None` when every waiter was cancelled.
//! - `DropState` only removes the entry it is called for; it never scans.
//!
//! Cohesive mechanism: `Waiter`, `ExtensionState`, `Map`, `GrantNext` and
//! `DropState` share the process-wide `Table`; splitting would separate the
//! lock state from its grant helper.

use std::{
	collections::{HashMap, VecDeque},
	sync::OnceLock,
};

use parking_lot::Mutex;

use tokio::sync::oneshot;

/// One queued lock request.
pub struct Waiter {

	/// The request id the window passed to `acquire`.
	pub RequestID:String,

	/// Wakes the waiting `acquire` future when the lock is handed to it.
	pub Sender:oneshot::Sender<()>,
}

/// Lock state for one extension id.
#[derive(Default)]
pub struct ExtensionState {

	/// The request currently holding the lock, if any.
	pub Held:Option<String>,

	/// Requests waiting for the lock, in arrival order.
	pub Waiters:VecDeque<Waiter>,
}

/// Backing storage for `Map`, initialised on first use.
static Table:OnceLock<Mutex<HashMap<String, ExtensionState>>> = OnceLock::new();

/// The process-wide lock table.
pub fn Map() -> &'static Mutex<HashMap<String, ExtensionState>> {

	Table.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Hand a free lock to the first waiter whose receiver is still alive.
pub fn GrantNext(State:&mut ExtensionState) {

	while let Some(Waiter) = State.Waiters.pop_front() {
		match Waiter.Sender.send(()) {
			Ok(()) => {
				State.Held = Some(Waiter.RequestID);

				return;
			},

			Err(_) => {
				// The waiter was cancelled before it could be woken; skip it.
			},
		}
	}

	State.Held = None;
}

/// Drop an extension's entry once nothing holds or waits for it.
pub fn DropState(
	Entries:&mut HashMap<String, ExtensionState>,

	ExtensionID:&str,
) {

	let Empty = Entries
		.get(ExtensionID)
		.is_some_and(|State| State.Held.is_none() && State.Waiters.is_empty());

	if Empty {
		Entries.remove(ExtensionID);
	}
}
