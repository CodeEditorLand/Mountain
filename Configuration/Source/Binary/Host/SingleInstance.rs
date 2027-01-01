//! # LibraryMountain::Binary::Host::SingleInstance: one Mountain per user
//!
//! ## Contract
//!
//! - Declares the single-instance children: `Startup` (claim the lock or
//!   forward argv), `Lock` (lockfile record, atomic publish and release),
//!   `Forward` (loopback hand-off to the primary), `Listen` (accept loop for
//!   the primary), `Deliver` (readiness-gated target delivery) and `Wait`
//!   (`--Wait` close tracking through a marker file).
//! - `MUST` use only `std` transport (loopback TCP on `127.0.0.1`) plus the
//!   already-locked `serde_json` crate: no dependency is added.
//! - `MUST NOT` re-export child items: callers use full paths.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their surfaces.

/// Lockfile path, record, atomic publish and release.
pub mod Lock;

/// Loopback hand-off of argv from a second launch to the primary.
pub mod Forward;

/// Primary accept loop over the loopback channel.
pub mod Listen;

/// Readiness-gated delivery of file and URI targets to Sky.
pub mod Deliver;

/// Startup claim: become primary, forward to the primary, or bypass.
pub mod Startup;

/// `--Wait` close tracking: marker file creation and cross-process wait.
pub mod Wait;
