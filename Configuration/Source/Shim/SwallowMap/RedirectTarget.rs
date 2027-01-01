//! # LibraryMountain::Shim::SwallowMap::RedirectTarget: swallowed-method target
//!
//! ## Contract
//!
//! - `SwallowMapRedirectTarget`: where to route a swallowed method: `Wind`, `Cocoon`, `Mountain`,
//!   `Output`, `Sky` or `None`.
//!
//! ## Limits
//!
//! - Plain data: carries no rule or action.

/// Where to route a swallowed method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwallowMapRedirectTarget {

	/// Route to the Wind frontend.
	Wind,

	/// Route to the Cocoon sidecar.
	Cocoon,

	/// Route to Mountain's native handlers.
	Mountain,

	/// Route to the output channel sink.
	Output,

	/// Route to the Sky workbench.
	Sky,

	/// No redirect target.
	None,
}
