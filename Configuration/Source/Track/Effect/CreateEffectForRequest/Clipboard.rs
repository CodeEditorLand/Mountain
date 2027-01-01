//! # CreateEffectForRequest::Clipboard: the clipboard methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the methods generated
//!   `EffectClaims::Claimed_Exact("Clipboard", MethodName)` accepts
//!   (`Clipboard.Read`, `Clipboard.Write` and the MainThread clipboard methods
//!   `readText` and `writeText`); the list is derived, not hand-listed here.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the read or write effect.
//! - Both directions MUST run `arboard` inside `spawn_blocking` so a
//!   synchronous platform clipboard call does not stall the runtime.
//! - `Clipboard.Read` MUST return `""` for an empty-clipboard error and `Err`
//!   for other read failures; `Clipboard.Write` MUST return `null` on success.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not read or write non-text clipboard formats.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Clipboard method predicate.
#[path = "Clipboard/Matches.rs"]
pub mod Matches;

/// Clipboard effect constructor.
#[path = "Clipboard/CreateEffect.rs"]
pub mod CreateEffect;
