//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Secrets: authentication secret helpers
//!
//! ## Contract
//!
//! - `AuthSecretNamespace::Const: &str`: app-level keyring namespace for
//!   host-owned dynamic-provider secrets.
//! - `ClientRegistrationKey::Fn(&str) -> String`: secret key holding the
//!   dynamic provider's `{ authorizationServer, clientId, clientSecret,
//!   label }` registration.
//! - `DynamicSessionsKey::Fn(&str, &str) -> String`: secret key holding the
//!   dynamic provider's token array for a client id.
//! - `ReadSecret::Fn(&MountainEnvironment, &str) -> Option<String>` and
//!   `WriteSecret::Fn(&MountainEnvironment, &str, &str) -> Result<(), String>`:
//!   read/write one secret from the host keyring; the value is never logged.
//!
//! ## Limits
//!
//! - The helpers only format keys and call `Secret::Provider::Trait`; they hold
//!   no state.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// App-level keyring namespace.
#[path = "Secrets/AuthSecretNamespace.rs"]
pub mod AuthSecretNamespace;

/// Dynamic-provider client registration key.
#[path = "Secrets/ClientRegistrationKey.rs"]
pub mod ClientRegistrationKey;

/// Dynamic-provider token array key.
#[path = "Secrets/DynamicSessionsKey.rs"]
pub mod DynamicSessionsKey;

/// Keyring secret reader.
#[path = "Secrets/ReadSecret.rs"]
pub mod ReadSecret;

/// Keyring secret writer.
#[path = "Secrets/WriteSecret.rs"]
pub mod WriteSecret;
