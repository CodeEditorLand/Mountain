//! # CreateEffectForRequest::Configuration::Matches: configuration method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `config.get`, `config.update`,
//!   `Configuration.Inspect`, `Configuration.Update`, the MainThread
//!   configuration methods `updateConfigurationOption` and
//!   `removeConfigurationOption`, and their `$`-prefixed aliases.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the configuration methods
/// claimed by `EffectClaims` (`config.get`, `config.update`,
/// `Configuration.Inspect`, `Configuration.Update`, the MainThread
/// `updateConfigurationOption` / `removeConfigurationOption` pair and their
/// `$`-prefixed aliases).
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Configuration").contains(&MethodName)
}
