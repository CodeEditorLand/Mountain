//! # LibraryMountain::Vine::Client::Lifecycle::IsShuttingDown: the client shutdown flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: delegates to
//!   `Vine::Client::Lifecycle::IsShuttingDown::Fn`, which reads the
//!   process-wide shutdown flag.
//!
//! ## Limits
//!
//! - Nothing locally: pass-through to the canonical Vine crate, which owns the
//!   flag and its memory ordering.

/// Reports whether the Vine client is marked for shutdown by delegating to the
/// canonical Vine client.
pub fn Fn() -> bool { Vine::Client::Lifecycle::IsShuttingDown::Fn() }
