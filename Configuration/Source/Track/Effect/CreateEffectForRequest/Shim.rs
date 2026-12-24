//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Shim: shim interceptor
//!
//! ## Contract
//!
//! - `Declining::Const: bool`: `true`, declaring that `None` from
//!   `CreateEffect::Fn` means "not mine" so the dispatcher's `TryDeclining!`
//!   continues the chain.
//! - `Matches::Fn(&str) -> bool`: returns true whenever the shim gate is
//!   enabled.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: returns a null-ack effect when `SwallowMap::ShouldSwallow`
//!   matches, otherwise `None`.
//! - Refuses a method not in the swallow map by returning `None` (mechanism:
//!   `match`/`if` in `CreateEffect::Fn`; the `TryDeclining!` chain continues).
//!
//! ## Limits
//!
//! - Does not run any handler logic; a swallowed method always resolves to JSON
//!   `null`.
//! - Ignores `Parameters`.
//!
//! Cohesive mechanism: `Declining::Const`, `Matches::Fn` and `CreateEffect::Fn`
//! are the shim domain contract read by the dispatcher macros.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// This domain may decline a method it claimed.
#[path = "Shim/Declining.rs"]
pub mod Declining;

/// Shim method predicate.
#[path = "Shim/Matches.rs"]
pub mod Matches;

/// Shim effect constructor.
#[path = "Shim/CreateEffect.rs"]
pub mod CreateEffect;
