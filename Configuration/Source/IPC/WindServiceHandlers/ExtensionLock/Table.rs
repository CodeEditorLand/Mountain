//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionLock::Table: process-wide
//! extension-lock table
//!
//! ## Contract
//!
//! - `Map() -> &'static Mutex<HashMap<String, ExtensionState>>`: returns the
//!   process-wide table, creating it on first call.
//! - `GrantNext(State:&mut ExtensionState)`: pops waiters until one receives
//!   the wake-up, sets `Held`/`HeldWindow` to that waiter's `RequestID`/
//!   `WindowID` and returns; with no live waiter it clears both.
//! - `DropState(Entries:&mut HashMap<String, ExtensionState>,
//!   ExtensionID:&str)`: removes `ExtensionID`'s entry when `Held` is `None`
//!   and `Waiters` is empty.
//! - `Release_Window(Entries:&mut HashMap<String, ExtensionState>,
//!   WindowID:&str)`: drops every waiter owned by the window, clears a lock
//!   held by the window and hands it to the next waiter, then removes empty
//!   entries. The window-close lifecycle hook in Binary calls this through
//!   `Acquire::Release_Window`.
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

	/// The window that made the request, when the proxy supplied one.
	pub WindowID:Option<String>,

	/// Wakes the waiting `acquire` future when the lock is handed to it.
	pub Sender:oneshot::Sender<()>,
}

/// Lock state for one extension id.
#[derive(Default)]
pub struct ExtensionState {
	/// The request currently holding the lock, if any.
	pub Held:Option<String>,

	/// The window that currently holds the lock, when known.
	pub HeldWindow:Option<String>,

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

				State.HeldWindow = Waiter.WindowID;

				return;
			},

			Err(_) => {
				// The waiter was cancelled before it could be woken; skip it.
			},
		}
	}

	State.Held = None;

	State.HeldWindow = None;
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

/// Releases every lock and waiter owned by one window. A held lock is handed
/// to the next waiter in line; empty entries are removed.
pub fn Release_Window(
	Entries:&mut HashMap<String, ExtensionState>,

	WindowID:&str,
) {
	let Keys:Vec<String> = Entries.keys().cloned().collect();

	for Key in Keys {
		let Some(State) = Entries.get_mut(&Key) else {
			continue;
		};

		State
			.Waiters
			.retain(|Each| Each.WindowID.as_deref() != Some(WindowID));

		if State.HeldWindow.as_deref() == Some(WindowID) {
			State.Held = None;

			State.HeldWindow = None;

			GrantNext(State);
		}
	}

	Entries.retain(|_, State| State.Held.is_some() || !State.Waiters.is_empty());
}
