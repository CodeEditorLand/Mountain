//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Parameters: language parameter readers
//!
//! ## Contract
//!
//! - Declares `StatusHandleOf` and `SourceAndLanguageOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own handle and
//!   source/language-id extraction.

/// Language-status handle reader.
pub mod StatusHandleOf;

/// Source and language-id reader.
pub mod SourceAndLanguageOf;
