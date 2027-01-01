//! # CreateEffectForRequest::Configuration::Request: configuration request parsing
//!
//! ## Contract
//!
//! - `ConfigurationRequest::RequestConfigurationRequest`: one normalized
//!   configuration update/remove request (`Key`, `Value`, `Target`,
//!   `Overrides`, `ScopeToLanguage`).
//! - `LegacyRequestOf::Fn(&Value) ->
//!   ConfigurationRequest::RequestConfigurationRequest`: parses the legacy
//!   `config.update` / `Configuration.Update` shapes.
//! - `MainThreadRequestOf::Fn(&Value, bool) ->
//!   ConfigurationRequest::RequestConfigurationRequest`: parses the
//!   MainThreadConfiguration positional shape.
//! - `ConfigurationUpdateRequestOf::Fn(&Value) ->
//!   ConfigurationRequest::RequestConfigurationRequest`: parses
//!   `Configuration.Update` from either the MainThreadConfiguration or the
//!   legacy wire shape.
//! - `InspectRequestOf::Fn(&Value) -> (String, Overrides::DTOOverrides)`:
//!   parses an inspect request (`config.get` / `Configuration.Inspect`) from
//!   the object `{ key | section, overrides? }` or positional `[key,
//!   overrides?]` shape.
//!
//! ## Limits
//!
//! - Pure parsers; they never read or write configuration values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Normalized configuration update/remove request.
#[path = "Request/ConfigurationRequest.rs"]
pub mod ConfigurationRequest;

/// Legacy request parser.
#[path = "Request/LegacyRequestOf.rs"]
pub mod LegacyRequestOf;

/// MainThreadConfiguration request parser.
#[path = "Request/MainThreadRequestOf.rs"]
pub mod MainThreadRequestOf;

/// `Configuration.Update` shape detector.
#[path = "Request/ConfigurationUpdateRequestOf.rs"]
pub mod ConfigurationUpdateRequestOf;

/// Inspect request parser.
#[path = "Request/InspectRequestOf.rs"]
pub mod InspectRequestOf;
