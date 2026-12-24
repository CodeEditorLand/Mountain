//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Parameters: authentication parameter readers
//!
//! ## Contract
//!
//! - `ProviderIDOf::Fn(&Value) -> String`: reads the provider id from a named
//!   `id`/`providerId` field or positional index `0`.
//! - `ScopesOf::Fn(&Value) -> Vec<String>`: reads requested scopes from
//!   positional index `1` (string array or `{ fallbackScopes }`) or a named
//!   `scopes` field.
//! - `SessionOptionsOf::Fn(&Value) -> Option<Value>`: reads the
//!   `AuthenticationGetSessionOptions` object from positional index `4` or a
//!   named `options` field.
//! - `DynamicProviderArgs::Fn(&Value) -> (String, String)`: reads
//!   `(providerId, clientId)` from named fields or positional indices `0` and
//!   `1`.
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from an empty string.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Provider id reader.
#[path = "Parameters/ProviderIDOf.rs"]
pub mod ProviderIDOf;

/// Requested scopes reader.
#[path = "Parameters/ScopesOf.rs"]
pub mod ScopesOf;

/// Session options reader.
#[path = "Parameters/SessionOptionsOf.rs"]
pub mod SessionOptionsOf;

/// Dynamic-provider argument reader.
#[path = "Parameters/DynamicProviderArgs.rs"]
pub mod DynamicProviderArgs;
