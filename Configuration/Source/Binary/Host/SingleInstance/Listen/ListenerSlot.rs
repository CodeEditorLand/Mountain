//! # LibraryMountain::Binary::Host::SingleInstance::Listen::ListenerSlot: listener slot accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<Option<TcpListener>>`: returns the listener slot,
//!   initializing it on first use.
//!
//! ## Limits
//!
//! - Never returns `None`; initializes to an empty slot.

/// Returns the listener slot, initializing it on first use.
pub(super) fn Fn() -> &'static Mutex<Option<TcpListener>> {

	Listener.get_or_init(|| Mutex::new(None))
}

use std::net::TcpListener;

use parking_lot::Mutex;

use super::Listener::Static as Listener;
