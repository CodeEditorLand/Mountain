//! # LibraryMountain::IPC::ReactorCoverage::Gap::Ring: process-wide gap ring handle
//!
//! ## Contract
//!
//! - `Fn()` MUST initialize a `Reactor::Coverage::GapRing` bounded to
//!   `Gap::Capacity::Const` on first call and return the same static reference
//!   afterwards.
//!
//! ## Limits
//!
//! - Thread-safe through the ring's own mutex; never panics on lock poisoning.

static RING: OnceLock<GapRing> = OnceLock::new();

/// Return the process-wide bounded gap ring, initializing it once.
pub fn Fn() -> &'static GapRing {
	RING.get_or_init(|| GapRing::new(super::Capacity::Const))
}

use std::sync::OnceLock;

use Reactor::Coverage::GapRing::GapRing;
