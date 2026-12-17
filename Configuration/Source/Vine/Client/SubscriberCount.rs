//! # Mountain::Vine::Client::SubscriberCount
//!
//! ## What this is
//!
//! Returns the number of currently active broadcast subscribers by delegating
//! to `Vine::Client::SubscriberCount`; diagnostic for detecting leaks.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a pass-through to the canonical Vine crate.

/// Public entry point for this module.
pub fn Fn() -> usize { ::Vine::Client::SubscriberCount::Fn() }
