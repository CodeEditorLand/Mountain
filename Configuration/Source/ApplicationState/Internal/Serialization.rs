//! # LibraryMountain::ApplicationState::Internal::Serialization: URL helpers
//!
//! ## Contract
//!
//! - `MUST` declare `URLSerializer` and `URLDeserializer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own URL encoding and
//!   decoding.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serde helper that serializes a `url::Url` to a JSON string.
pub mod URLSerializer;

/// Serde helper that deserializes a JSON string into a `url::Url`.
pub mod URLDeserializer;
