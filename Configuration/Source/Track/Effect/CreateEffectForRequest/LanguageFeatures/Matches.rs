//! # CreateEffectForRequest::LanguageFeatures::Matches: registration wire predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true when `MethodName` starts with `register_` and
//!   ends with `_provider` (the legacy notification registration wires).
//!
//! ## Limits
//!
//! - Predicate only; the registration table is the generated
//!   `Registration::Const`.

/// Returns `true` when `MethodName` is claimed by the `LanguageFeatures`
/// domain.
pub fn Fn(MethodName: &str) -> bool {
	MethodName.starts_with("register_") && MethodName.ends_with("_provider")
}
