//! # Mountain::IPC::WindServiceHandlers::ExtensionLock::Table
//!
//! ## What this is
//!
//! Process-wide extension-lock table: one `ExtensionState` per extension id
//! holding the granted request id (`Held`) and the FIFO queue of waiting
//! requests (`Waiters`), each waiter carrying the oneshot sender that grants
//! it. `Map` owns the table, `GrantNext` hands a freed lock to the first
//! waiter whose receiver is still alive, and `DropState` removes an extension's
//! entry once nothing holds or waits for it.
//!
//! ## What it refuses
//!
//! - A duplicate grant: `GrantNext` runs only after the previous holder
//!   released (or was cancelled), and sets `Held` to the one waiter it woke.
//! - A dead waiter: a sender whose receiver was dropped is skipped, not
//!   granted.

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
