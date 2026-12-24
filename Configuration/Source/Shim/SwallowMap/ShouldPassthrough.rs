//! # LibraryMountain::Shim::SwallowMap::ShouldPassthrough: passthrough check
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for `Passthrough`.
//!
//! ## Limits
//!
//! - Delegates rule matching to `Decide::Fn`.

use super::{Decide, SwallowAction};

/// Quick check: should this method pass through to VS Code?
pub fn Fn(method:&str) -> bool {
	matches!(Decide::Fn(method).0, SwallowAction::Enum::Passthrough)
}
