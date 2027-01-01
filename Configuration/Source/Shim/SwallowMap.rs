//! # LibraryMountain::Shim::SwallowMap: pattern-matching decision engine
//!
//! ## Contract
//!
//! - `Decide::Fn(&str) -> (SwallowAction::SwallowMapSwallowAction,
//!   RedirectTarget::SwallowMapRedirectTarget)`: checks the generated
//!   `SwallowPolicy` rows of `Generated_Transport_SurfaceDescriptor` in order;
//!   the first prefix match wins.
//! - `ShouldSwallow::Fn(&str) -> bool`: true for `Swallow` and `Discard`.
//! - `ShouldPassthrough::Fn(&str) -> bool`: true only for `Passthrough`.
//! - `GetRedirectTarget::Fn(&str) -> RedirectTarget::SwallowMapRedirectTarget`:
//!   returns the rule's target only for `Swallow` and `Mixed`; otherwise
//!   `None`.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//! - Refuses to report a redirect for a passthrough or discard method
//!   (mechanism: `match` in `GetRedirectTarget::Fn`).
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching; the rule rows live in the
//!   generated SurfaceDescriptor projection of Common `Route::Swallow`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Decide;

pub mod GetRedirectTarget;

pub mod RedirectTarget;

pub mod ShouldPassthrough;

pub mod ShouldSwallow;

pub mod SwallowAction;
