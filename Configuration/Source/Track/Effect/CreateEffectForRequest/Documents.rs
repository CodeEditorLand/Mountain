//! # CreateEffectForRequest::Documents: the document methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `Document.Save`, `Document.SaveAs`
//!   and the MainThread document methods `trySaveDocument`, `tryOpenDocument`
//!   and `tryCreateDocument`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `MUST` reject an empty original URI and an unparsable original URI with
//!   `Err` (mechanism: early `return Err` and `Spanned`).
//! - `Document.SaveAs` MUST treat a missing or unparsable target URI as `None`
//!   (mechanism: `transpose().unwrap_or(None)`).
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve or create target documents; the provider owns saving.
//!
//! Implementation detail: `Uri::UriString::Fn`, `Uri::ParsedURI::Fn` and
//! `Save::SaveDocumentAt::Fn` are private helpers used only by
//! `CreateEffect::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Document method predicate.
#[path = "Documents/Matches.rs"]
pub mod Matches;

/// Document effect constructor.
#[path = "Documents/CreateEffect.rs"]
pub mod CreateEffect;

/// Document URI helpers.
#[path = "Documents/Uri.rs"]
pub mod Uri;

/// Document save helper.
#[path = "Documents/Save.rs"]
pub mod Save;
