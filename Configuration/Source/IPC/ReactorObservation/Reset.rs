//! # LibraryMountain::IPC::ReactorObservation::Reset: clear module-local state
//!
//! ## Contract
//!
//! - `Fn()` clears the native notification counter, the explicit-discard ring,
//!   the failure gap ring and the failure ring; without `ReactorParity` it also
//!   replaces the module-local ledger with an empty one. With `ReactorParity`
//!   it resets `coverage:native` health through
//!   `ReactorParity::Runtime::Reset`.
//! - The shared `ReactorParity::Runtime` ledger is owned by `ReactorParity` and
//!   is not cleared here.
//!
//! ## Limits
//!
//! - Intended for tests and explicit diagnostic resets; production callers do
//!   not need to reset cumulative counters.

/// Clear module-local observation state and native health.
pub fn Fn() { super::State::Reset() }
