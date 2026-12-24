//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Flag: positional boolean extractors
//!
//! ## Contract
//!
//! - `BoolAt::Fn` / `BoolAtTrue::Fn`: positional boolean extractors with
//!   `false` / `true` fallback.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from `false` or `true`.

/// `BoolAt` extractor.
pub mod BoolAt;

/// `BoolAtTrue` extractor.
pub mod BoolAtTrue;
