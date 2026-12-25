//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values: chat and embedding payload helpers
//!
//! ## Contract
//!
//! - `EstimateTokens::Fn(&Value) -> u64`: estimates a token count from the
//!   serialized size of a value.
//! - `ArrayOf::Fn(&Value) -> Vec<Value>`: extracts an array from a bare array
//!   or a `{ value: [...] }` envelope.
//! - `VerifyChatBinaryParts::Fn(&Value, &str) -> Result<(), String>`: verifies
//!   the base64 binary envelope of chat messages and response parts.
//! - `URLOfValue::Fn(&Value) -> Option<URL>`: parses a URI string or component
//!   record into a `URL`.
//!
//! ## Limits
//!
//! - The helpers are pure and hold no state.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Token estimate.
#[path = "Values/EstimateTokens.rs"]
pub mod EstimateTokens;

/// Array payload reader.
#[path = "Values/ArrayOf.rs"]
pub mod ArrayOf;

/// Chat binary envelope guard.
#[path = "Values/VerifyChatBinaryParts.rs"]
pub mod VerifyChatBinaryParts;

/// URI parser.
#[path = "Values/URLOfValue.rs"]
pub mod URLOfValue;
