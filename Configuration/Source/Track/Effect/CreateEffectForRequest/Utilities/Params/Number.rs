//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Number: positional integer extractors
//!
//! ## Contract
//!
//! - `U64At::Fn`, `U64AtOr::Fn`, `I64At::Fn`, `I64AtOr::Fn`: positional integer
//!   extractors with `0` or the supplied default fallback.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from zero.

/// `U64At` extractor.
pub mod U64At;

/// `U64AtOr` extractor.
pub mod U64AtOr;

/// `I64At` extractor.
pub mod I64At;

/// `I64AtOr` extractor.
pub mod I64AtOr;
