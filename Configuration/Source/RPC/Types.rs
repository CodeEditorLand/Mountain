//! # Mountain::RPC::Types: shared RPC envelopes
//!
//! ## What this is
//!
//! Shared type definitions for RPC services: generic `Request` and `Response`
//! envelopes; it declares both children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   envelopes.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Generic request envelope wrapping typed payload data.
pub mod Request;

/// Generic response envelope wrapping typed payload data.
pub mod Response;
