//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::NextRequestIdentifier: next request id
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the next numeric extHost request identifier for
//!   drop/paste edit provider calls.
//!
//! ## Limits
//!
//! - Process-local monotonic counter only.

/// Returns the next numeric extHost request identifier for drop/paste edit
/// provider calls.
pub(crate) fn Fn() -> u64 {

	RequestIdentifierCounter::Const.fetch_add(1, Ordering::Relaxed)
}

use std::sync::atomic::Ordering;

use super::RequestIdentifierCounter;
