//! # LibraryMountain::Shim::SwallowMap: pattern-matching decision engine
//!
//! ## Contract
//!
//! - `Decide::Fn(&str) -> (SwallowAction::Enum, RedirectTarget::Enum)`: checks
//!   `Rules::Const` in order; the first prefix match wins.
//! - `ShouldSwallow::Fn(&str) -> bool`: true for `Swallow` and `Discard`.
//! - `ShouldPassthrough::Fn(&str) -> bool`: true only for `Passthrough`.
//! - `GetRedirectTarget::Fn(&str) -> RedirectTarget::Enum`: returns the rule's
//!   target only for `Swallow` and `Mixed`; otherwise `None`.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//! - Refuses to report a redirect for a passthrough or discard method
//!   (mechanism: `match` in `GetRedirectTarget::Fn`).
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching and does not expose the
//!   rule table; `Rules::Const` is private to `SwallowMap`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Decide;

pub mod GetRedirectTarget;

pub mod RedirectTarget;

pub mod Rule;

pub mod Rules;

pub mod ShouldPassthrough;

pub mod ShouldSwallow;

pub mod SwallowAction;
