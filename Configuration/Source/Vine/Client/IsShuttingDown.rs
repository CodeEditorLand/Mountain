//! # Mountain::Vine::Client::IsShuttingDown
//!
//! ## What this is
//!
//! Checks whether the Vine client has been marked for shutdown by delegating
//! to `Vine::Client::IsShuttingDown`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a pass-through to the canonical Vine crate.

/// Public entry point for this module.
pub fn Fn() -> bool { ::Vine::Client::IsShuttingDown::Fn() }
