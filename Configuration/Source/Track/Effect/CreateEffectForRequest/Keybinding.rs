//! # CreateEffectForRequest::Keybinding: the keybinding method
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true only for `Keybinding.GetResolved`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that reads the resolved keybinding.
//! - Refuses any other method with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not read or mutate keybindings; it only returns the provider's
//!   resolved set.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Keybinding method predicate.
#[path = "Keybinding/Matches.rs"]
pub mod Matches;

/// Keybinding effect constructor.
#[path = "Keybinding/CreateEffect.rs"]
pub mod CreateEffect;
