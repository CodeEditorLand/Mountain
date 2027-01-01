//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Grove::Matches: Grove method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for every `grove:*` method.
//!
//! ## Limits
//!
//! - Reads the `grove:` prefix directly; no effect construction.
//!
//! Because: the Rest effect-claims extractor reads this predicate's literal
//! `starts_with("grove:")` as a `Prefix` claim. Delegating to
//! `crate::EffectClaims::Matches("Grove", MethodName)` made the extractor look
//! up the generated table's Grove row, which had degraded to `("*", "Gate")`;
//! a Gate matches every method, and because Grove is tried before Git, Task,
//! Authentication and MainThread in `CreateEffectForRequest`, it swallowed
//! every MainThread method (onUnexpectedError, logExtensionHostMessage,
//! createLogger, ...) with `Unhandled grove command: <name>`.

/// Returns whether `MethodName` is a `grove:*` service registry method.
pub fn Fn(MethodName: &str) -> bool { MethodName.starts_with("grove:") }
