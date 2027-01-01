//! # CreateEffectForRequest::Configuration::Overrides: configuration overrides parsing
//!
//! ## Contract
//!
//! - `OverridesOf::Fn(Option<&Value>) -> Overrides::DTOOverrides`: parses a
//!   serialized `Overrides::DTOOverrides` from an optional wire value (object
//!   or identifier string).
//! - `ScopeToLanguageOf::Fn(Option<&Value>) -> Option<bool>`: reads an optional
//!   boolean `scopeToLanguage` flag.
//!
//! ## Limits
//!
//! - A malformed overrides object falls back to
//!   `Overrides::DTOOverrides::default()`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serialized overrides parser.
#[path = "Overrides/OverridesOf.rs"]
pub mod OverridesOf;

/// `scopeToLanguage` flag reader.
#[path = "Overrides/ScopeToLanguageOf.rs"]
pub mod ScopeToLanguageOf;
