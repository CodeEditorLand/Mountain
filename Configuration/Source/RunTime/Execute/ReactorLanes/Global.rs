//! # LibraryMountain::RunTime::Execute::ReactorLanes::Global: process-wide lane handle
//!
//! ## Contract
//!
//! - `Fn()` MUST initialize the process-wide `Handle` once with
//!   `[Capacity::Fn(Interactive), Capacity::Fn(Normal),
//!   Capacity::Fn(Background)]` and return the same handle afterwards.
//!
//! ## Limits
//!
//! - The handle is process-wide and never shut down; its semaphores stay open
//!   for the process lifetime.

/// Returns the process-wide bounded lane handle, initializing it once.
pub fn Fn() -> &'static Handle {

	static GLOBAL:OnceLock<Handle> = OnceLock::new();

	GLOBAL.get_or_init(|| {
		Handle::New([
			Capacity::Fn(Lane::Interactive),

			Capacity::Fn(Lane::Normal),

			Capacity::Fn(Lane::Background),
		])
	})
}

use std::sync::OnceLock;

use super::{Capacity, Handle::Handle, Lane::Enum as Lane};
