//! # LibraryMountain::Vine::Client::IsShuttingDown: the client shutdown flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: delegates to `Vine::Client::IsShuttingDown::Fn`, which
//!   reads the process-wide shutdown flag.
//!
//! ## Limits
//!
//! - Nothing locally: pass-through to the canonical Vine crate, which owns the
//!   flag and its memory ordering.

/// Reports whether the Vine client is marked for shutdown by delegating to the
/// canonical Vine client.
pub fn Fn() -> bool { Vine::Client::IsShuttingDown::Fn() }
