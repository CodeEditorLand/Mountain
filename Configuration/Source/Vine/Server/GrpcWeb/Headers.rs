//! # LibraryMountain::Vine::Server::GrpcWeb::Headers: CORS and status headers
//!
//! ## Contract
//!
//! - Declares the header children: `ApplyCors`, `InitialStatus` and
//!   `Sanitize`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one header
//!   helper.

/// Adds CORS headers for one response.
pub mod ApplyCors;

/// Reads a trailers-only status from response headers.
pub mod InitialStatus;

/// Strips CR/LF from a status message.
pub mod Sanitize;
