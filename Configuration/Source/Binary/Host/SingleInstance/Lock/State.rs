//! # LibraryMountain::Binary::Host::SingleInstance::Lock::State: owned-lockfile state
//!
//! ## Contract
//!
//! - `Owned::Struct`: the lockfile path and token currently owned by this
//!   process.
//! - `OwnedCell::Static`: `OnceLock<Mutex<Option<Owned>>>` process-wide slot.
//! - `OwnedSlot::Fn()`: returns the owned-lockfile slot, initializing it on
//!   first use.
//!
//! ## Limits
//!
//! - In-memory only; no persistence across process restarts.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The lockfile currently owned by this process.
pub mod Owned;

/// Process-wide owned-lockfile cell.
pub mod OwnedCell;

/// Accessor for the owned-lockfile cell.
pub mod OwnedSlot;
