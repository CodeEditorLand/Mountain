//! # LibraryMountain::Binary::Host::DebugREPL::BoundPort: port the listener actually bound
//!
//! ## Contract
//!
//! - `Set(<Port>)`: records the port `Install` bound (first call wins).
//! - `Get() -> Option<u16>`: the recorded port, or `None` before `Install`
//!   binds.
//!
//! ## Limits
//!
//! - In-memory only; a `OnceLock`. `eval` callbacks use this port so a later
//!   environment change cannot redirect them away from the listener.

/// Records the bound listener port (first call wins).
pub fn Set(Port:u16) {
	let _ = Slot().set(Port);
}

/// Returns the bound listener port, or `None` before `Install` binds.
pub fn Get() -> Option<u16> {
	Slot().get().copied()
}

/// The bound-port slot.
fn Slot() -> &'static OnceLock<u16> {
	static Port:OnceLock<u16> = OnceLock::new();

	&Port
}

use std::sync::OnceLock;
