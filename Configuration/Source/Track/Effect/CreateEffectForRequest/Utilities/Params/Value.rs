//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Value: positional and object value extractors
//!
//! ## Contract
//!
//! - `ValAt::Fn(&Value, usize) -> Value`: positional clone with `Null`
//!   fallback.
//! - `ObjVal::Fn(&Value, &str) -> Value`: object-field clone with `Null`
//!   fallback.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from `Null`.

/// `ValAt` extractor.
pub mod ValAt;

/// `ObjVal` extractor.
pub mod ObjVal;
