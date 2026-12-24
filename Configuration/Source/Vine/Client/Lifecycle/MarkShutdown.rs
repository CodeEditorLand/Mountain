//! # LibraryMountain::Vine::Client::Lifecycle::MarkShutdown: flip shutdown flag
//!
//! ## Contract
//!
//! - `Fn()`: delegates to `Vine::Client::Lifecycle::MarkShutdown::Fn`, which stores `true`
//!   in the canonical shutdown flag and, with the `multiplexer` feature, closes
//!   every multiplexer.
//! - `MUST NOT` report success for a later notification or request: the
//!   canonical client reads the flag first and returns an error.
//!
//! ## Limits
//!
//! - Thin pass-through: performs no local state change and does not wait for
//!   in-flight calls to finish or clear the flag.
//! - The flag itself lives in the Vine crate; this module only preserves the
//!   Mountain path.

/// Flips the canonical Vine-client shutdown flag; later sends fail.
pub fn Fn() { Vine::Client::Lifecycle::MarkShutdown::Fn() }
