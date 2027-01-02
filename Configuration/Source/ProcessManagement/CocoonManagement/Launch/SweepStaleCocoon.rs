//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon: pre-boot verified stale-owner sweep
//!
//! ## Contract
//!
//! - Delegates to the shared `Sidecar::Sweep_Stale` helper for the `"cocoon"` family: image
//!   basename, bootstrap script command-line fragment and creation-time bound verify stale owners
//!   before terminating them; other listeners are logged and left running.
//! - `MUST` keep the child `Fn` path for callers.
//!
//! ## Limits
//!
//! - Best-effort only; a failure does not abort Mountain boot.
//!
//! Schema index: this file declares its child only.

/// Sweeps a verified stale Cocoon listener on `Port` before Cocoon boots.
pub mod Fn;
