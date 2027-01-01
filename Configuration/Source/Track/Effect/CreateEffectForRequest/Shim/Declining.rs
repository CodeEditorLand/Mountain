//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Shim::Declining: shim decline declaration
//!
//! ## Contract
//!
//! - `Const: bool`: `true`, declaring that `None` from `CreateEffect::Fn` means
//!   "not mine" so the dispatcher's `TryDeclining!` continues the chain.
//!
//! ## Limits
//!
//! - `Lower::Track` refuses a tree where this declaration and the
//!   `TryDeclining!` dispatch disagree.

/// This domain may decline a method it claimed.
///
/// `None` from `CreateEffect::Fn` means "not mine", and the dispatcher's
/// `TryDeclining!` hands the method to the next domain. Every other domain is
/// dispatched with `Try!`, where `None` is the matched-without-handler error,
/// because a domain that claimed a method and then had no handler is a defect
/// rather than a decision. The declaration lives here as well as in the
/// dispatcher so a reader of this module knows which contract its `None`
/// follows; `Lower::Track` refuses a tree where the two disagree.
pub const Const: bool = true;
