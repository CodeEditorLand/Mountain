//! # LibraryMountain::RunTime::Execute::ReactorLanes::Global: process-wide lane handle
//!
//! ## Contract
//!
//! - `Fn()` returns the process-wide handle once, wrapping the same
//!   `Hosted::Execution::Global::Fn()` owner; capacities are read by the owner
//!   once on first use.
//!
//! ## Limits
//!
//! - The handle is process-wide and never shut down; its semaphores stay open
//!   for the process lifetime.

/// Returns the process-wide bounded lane handle, initializing it once.
pub fn Fn() -> &'static Handle {

	static GLOBAL:OnceLock<Handle> = OnceLock::new();

	GLOBAL.get_or_init(|| {
		Handle::From_Inner(Hosted::Execution::Global::Fn().clone())
	})
}

use std::sync::OnceLock;

use super::Handle::Handle;
