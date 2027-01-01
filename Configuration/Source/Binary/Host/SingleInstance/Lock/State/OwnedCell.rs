//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State::OwnedCell: owned-lockfile cell
//!
//! ## Contract
//!
//! - `Static`: `OnceLock<Mutex<Option<Owned::StateOwned>>>` process-wide slot.
//!
//! ## Limits
//!
//! - Initialized lazily on first use.

pub(super) static Static: OnceLock<Mutex<Option<Owned>>> = OnceLock::new();

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::Owned::StateOwned as Owned;
