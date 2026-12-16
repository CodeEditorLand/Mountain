//! Effect creation and routing for Track. Two siblings:
//! `CreateEffectForRequest::Fn` (the central router with one domain
//! sub-module per file) and `MappedEffectType::MappedEffect` (the typed
//! result alias). No `pub use` re-exports: callers spell the full path.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Typed effect result alias.
#[macro_use]
pub mod MappedEffectType;

/// Central effect router: maps method names to effect constructors.
pub mod CreateEffectForRequest;
