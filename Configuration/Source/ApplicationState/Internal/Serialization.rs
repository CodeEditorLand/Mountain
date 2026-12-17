//! # Mountain::ApplicationState::Internal::Serialization: URL helpers
//!
//! ## What this is
//!
//! URL serialization helpers for JSON persistence: encoding and decoding URI
//! strings across state boundaries; it declares `URLSerializer` and
//! `URLDeserializer` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   encoding.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URL encoder (struct fields to query-parameter format).
pub mod URLSerializer;

/// URL decoder (query-parameter format back to struct fields).
pub mod URLDeserializer;
