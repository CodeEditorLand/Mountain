//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State::OwnedSlot: owned-lockfile accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<Option<Owned::StateOwned>>`: returns the
//!   owned-lockfile slot, initializing it on first use.
//!
//! ## Limits
//!
//! - Never returns `None`; initializes to an empty slot.

/// Returns the owned-lockfile slot, initializing it on first use.
pub(crate) fn Fn() -> &'static Mutex<Option<Owned>> {

	OwnedCell.get_or_init(|| Mutex::new(None))
}

use parking_lot::Mutex;

use super::{Owned::StateOwned as Owned, OwnedCell::Static as OwnedCell};
