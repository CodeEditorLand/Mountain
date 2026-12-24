//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Location: path text reader
//!
//! ## Contract
//!
//! - Declares the `Path` filesystem path reader.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the reader.

/// Reads filesystem path text from a bare string, `{path}`, or a positional
/// URI.
pub mod Path;
