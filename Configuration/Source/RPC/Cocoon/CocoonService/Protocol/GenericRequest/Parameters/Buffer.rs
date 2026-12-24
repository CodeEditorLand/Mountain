//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Buffer: byte-vector reader
//!
//! ## Contract
//!
//! - Declares the `Bytes` byte-vector reader.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the reader.

/// Reads bytes at an object field or positional index.
pub mod Bytes;

pub(super) mod Byte_Value;
