//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Mapping: value-to-DTO mapping helpers
//!
//! ## Contract
//!
//! - Declares `URLOf` and `LanguageStatusItemOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own URI parsing and language status
//!   item mapping.

/// URI value parser.
#[path = "Mapping/URLOf.rs"]
pub mod URLOf;

/// Language status item mapper.
#[path = "Mapping/LanguageStatusItemOf.rs"]
pub mod LanguageStatusItemOf;
