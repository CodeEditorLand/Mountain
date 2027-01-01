//! # LibraryMountain::Shim::SwallowMap::SwallowAction: intercepted-method action
//!
//! ## Contract
//!
//! - `SwallowMapSwallowAction`: what to do with an intercepted method: `Swallow`, `Passthrough`,
//!   `Mixed` or `Discard`.
//!
//! ## Limits
//!
//! - Plain data: carries no rule or redirect target.

/// What to do with an intercepted method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwallowMapSwallowAction {

	/// Let the shim handle the method and return its own response.
	Swallow,

	/// Let the method continue to VS Code.
	Passthrough,

	/// Handle part of the method and pass part through.
	Mixed,

	/// Drop the method without a response.
	Discard,
}
