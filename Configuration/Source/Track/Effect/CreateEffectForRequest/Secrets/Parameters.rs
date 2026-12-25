//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Secrets::Parameters: secret parameter helpers
//!
//! ## Contract
//!
//! - `ExtractSecretKey::Fn(&Value) -> (String, String)`: extracts `(Key,
//!   ExtensionIdentifier)` from an object (`key`, `extension_id` or
//!   `extensionId`) or from positional parameters (index 0 key, index 2
//!   extension identifier); missing fields fall back to `""` and `"unknown"`.
//!
//! ## Limits
//!
//! - Does not validate the key or extension identifier.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Secret key and extension identifier extractor.
#[path = "Parameters/ExtractSecretKey.rs"]
pub mod ExtractSecretKey;
