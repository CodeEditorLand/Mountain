//! # LibraryMountain::Shim::SwallowMap::Decide: decide an intercepted method
//!
//! ## Contract
//!
//! - `Fn(&str) -> (SwallowAction::Enum, RedirectTarget::Enum)`: checks
//!   `Rules::Const` in order; the first prefix match wins.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching.

use super::{
	RedirectTarget,
	Rules,
	SwallowAction,
};

/// Decide what to do with a given method name.
pub fn Fn(method:&str) -> (SwallowAction::Enum, RedirectTarget::Enum) {
	for rule in Rules::Const {
		if method.starts_with(rule.pattern) {
			return (rule.action, rule.Target);
		}
	}

	(SwallowAction::Enum::Passthrough, RedirectTarget::Enum::None)
}
