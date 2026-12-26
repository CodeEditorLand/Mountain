//! # LibraryMountain::Shim::SwallowMap::ShouldSwallow: swallow check
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `Swallow` and `Discard`.
//!
//! ## Limits
//!
//! - Delegates rule matching to `Decide::Fn`.

/// Quick check: should this method be swallowed (or discarded)?
pub fn Fn(method:&str) -> bool {

	let (action, _) = Decide::Fn(method);

	matches!(
		action,

		SwallowAction::Enum::Swallow | SwallowAction::Enum::Discard
	)
}

use super::{Decide, SwallowAction};
