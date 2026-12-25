//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Ownership: process ownership and release
//!
//! Router for token-checked release, process-owned state, recorded-PID
//! liveness and the RAII guard; each child owns one leaf.

/// Remove the lockfile when its token matches.
#[path = "ReleaseOwned.rs"]
pub mod ReleaseOwned;

/// Remember the lockfile owned by this process.
#[path = "Remember.rs"]
pub mod Remember;

/// Release the recorded lockfile.
#[path = "Release.rs"]
pub mod Release;

/// RAII guard that releases the lockfile on drop.
#[path = "Guard.rs"]
pub mod Guard;

/// Process-local owned-lockfile state.
#[path = "State.rs"]
pub mod State;

/// Whether a recorded primary PID is still running.
#[path = "ProcessAlive.rs"]
pub mod ProcessAlive;
