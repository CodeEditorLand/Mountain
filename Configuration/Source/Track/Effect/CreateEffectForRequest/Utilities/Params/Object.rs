//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Object: object-field extractors
//!
//! ## Contract
//!
//! - `ObjStr::Fn`, `ObjBool::Fn`, `ObjF64::Fn`: object-field extractors with
//!   `""`, `false` or `None` fallback.
//! - `StrObjOrPos::Fn(&Value, &str, usize) -> &str`: reads an object key when
//!   the input is an object, otherwise the positional index.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from an empty string, `false` or
//!   `None`.

/// `ObjStr` extractor.
pub mod ObjStr;

/// `ObjBool` extractor.
pub mod ObjBool;

/// `ObjF64` extractor.
pub mod ObjF64;

/// `StrObjOrPos` extractor.
pub mod StrObjOrPos;
