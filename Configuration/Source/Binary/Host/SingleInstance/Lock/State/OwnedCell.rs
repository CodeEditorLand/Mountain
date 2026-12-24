//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State::OwnedCell: owned-lockfile cell
//!
//! ## Contract
//!
//! - `Static`: `OnceLock<Mutex<Option<Owned::Struct>>>` process-wide slot.
//!
//! ## Limits
//!
//! - Initialized lazily on first use.

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::Owned::Struct as Owned;

pub(super) static Static:OnceLock<Mutex<Option<Owned>>> = OnceLock::new();
