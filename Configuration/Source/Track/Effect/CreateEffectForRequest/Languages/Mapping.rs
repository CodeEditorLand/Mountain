//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Mapping: value-to-DTO mapping helpers
//!
//! ## Contract
//!
//! - Declares `UrlOf` and `LanguageStatusItemOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own URI parsing and language
//!   status item mapping.

/// URI value parser.
pub mod UrlOf;

/// Language status item mapper.
pub mod LanguageStatusItemOf;
