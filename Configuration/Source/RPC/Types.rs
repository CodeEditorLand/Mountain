//! # LibraryMountain::RPC::Types: shared RPC envelopes
//!
//! ## Contract
//!
//! - Schema index: declares `Request` and `Response`; holds no definition of
//!   its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Request` and `Response` own the
//!   envelopes.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Generic request envelope wrapping typed payload data.
pub mod Request;

/// Generic response envelope wrapping typed payload data.
pub mod Response;
