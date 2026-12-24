//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Text: positional string extractors
//!
//! ## Contract
//!
//! - `StrAt::Fn(&Value, usize) -> &str`, `StringAt::Fn(&Value, usize) ->
//!   String` and `StringAtOr::Fn(&Value, usize, &str) -> String`: positional
//!   string extractors with `""` or the supplied default fallback.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from an empty string.

/// `StrAt` extractor.
pub mod StrAt;

/// `StringAt` extractor.
pub mod StringAt;

/// `StringAtOr` extractor.
pub mod StringAtOr;
