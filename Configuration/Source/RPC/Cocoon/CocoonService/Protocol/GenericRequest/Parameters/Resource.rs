//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Resource: URI text readers
//!
//! ## Contract
//!
//! - Declares the three URI text readers: `Uri`, `Uri_At` and `Uri_Field`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each reader.

/// Reads URI text from a bare string, `{uri}`, or first positional.
pub mod Uri;

/// Reads URI text at a positional index.
pub mod Uri_At;

/// Reads URI text at an object field or positional index.
pub mod Uri_Field;

pub(super) mod Uri_Value;
