//! # Mountain::Vine::Client::MarkShutdown: flip shutdown flag
//!
//! ## What this is
//!
//! Flips the global Vine-client shutdown flag via `Vine::Client::MarkShutdown`;
//! called from `RunTime::Shutdown::ShutdownCocoonWithRetry` just before
//! `HardKillCocoon` so inflight notifications after SIGKILL return silently.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pass-through to the canonical Vine crate.

/// Public entry point for this module.
pub fn Fn() { ::Vine::Client::MarkShutdown::Fn() }
