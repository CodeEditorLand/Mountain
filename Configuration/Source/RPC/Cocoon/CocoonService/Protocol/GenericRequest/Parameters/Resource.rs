//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource: URI text readers
//!
//! ## Contract
//!
//! - Declares the three URI text readers: `URI`, `URI_At` and `URI_Field`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each reader.

/// Reads URI text from a bare string, `{uri}`, or first positional.
pub mod URI;

/// Reads URI text at a positional index.
pub mod URI_At;

/// Reads URI text at an object field or positional index.
pub mod URI_Field;

pub(super) mod URI_Value;
