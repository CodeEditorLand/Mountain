//! # LibraryMountain::Shim::SwallowMap::GetRedirectTarget: redirect target lookup
//!
//! ## Contract
//!
//! - `Fn(&str) -> RedirectTarget::SwallowMapRedirectTarget`: returns the rule's
//!   target only for `Swallow` and `Mixed`; otherwise `None`.
//! - Refuses to report a redirect for a passthrough or discard method
//!   (mechanism: `match` on the action).
//!
//! ## Limits
//!
//! - Delegates rule matching to `Decide::Fn`.

/// Get the redirect target for a method.
pub fn Fn(method: &str) -> RedirectTarget::SwallowMapRedirectTarget {
	let (action, Target) = Decide::Fn(method);

	if matches!(
		action,
		SwallowAction::SwallowMapSwallowAction::Swallow
			| SwallowAction::SwallowMapSwallowAction::Mixed
	) {
		Target
	} else {
		RedirectTarget::SwallowMapRedirectTarget::None
	}
}

use super::{Decide, RedirectTarget, SwallowAction};
