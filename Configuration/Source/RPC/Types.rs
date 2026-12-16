//! Shared type definitions for RPC services. Generic `Request` /
//! `Response` envelopes; expand as cross-service types accumulate.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Generic request envelope wrapping typed payload data.
pub mod Request;

/// Generic response envelope wrapping typed payload data.
pub mod Response;
