//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Guard: RAII lock guard
//!
//! ## Contract
//!
//! - `LockGuard`: unit guard kept alive by `Entry::Boot::Fn`; dropping it calls
//!   `Release::Fn` (mechanism: `ImplDrop`).
//!
//! ## Limits
//!
//! - Holds no data; release is process-wide and idempotent.

/// Releases the lockfile when the guard is dropped.
#[path = "Guard/ImplDrop.rs"]
pub mod ImplDrop;

/// RAII guard kept alive by `Entry::Boot::Fn`; dropping it releases the
/// lockfile.
pub struct LockGuard;
