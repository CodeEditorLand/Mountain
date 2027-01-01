//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Shim::Matches: shim method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true whenever the shim gate is enabled.
//!
//! ## Limits
//!
//! - Reads the shim gate only; no effect construction.

/// Returns whether the shim gate is enabled.
///
/// True gives this module priority over every other domain module in the
/// dispatcher chain.
pub fn Fn(_method: &str) -> bool { Gate::Enabled::Fn() }

use crate::Shim::Gate;
