//! # LibraryMountain::Shim::SwallowMap::Rule: one prefix rule
//!
//! ## Contract
//!
//! - `Struct { pattern, action, Target }`: one prefix rule: the pattern to
//!   match, the action to take and the redirect target.
//!
//! ## Limits
//!
//! - Plain data: the built-in table lives in `Rules::Const`.

/// One prefix rule: the pattern to match, the action to take and the redirect
/// target.
pub(super) struct Struct {

	/// Method-name prefix this rule matches.
	pub(super) pattern:&'static str,

	/// Action to take when `pattern` matches.
	pub(super) action:SwallowAction::Enum,

	/// Redirect target to report with `action`.
	pub(super) Target:RedirectTarget::Enum,
}

use super::{RedirectTarget, SwallowAction};
