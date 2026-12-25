//! # LibraryMountain::Binary::Build::Builder::Scheme::Response: CORS and error response builders
//!
//! ## Contract
//!
//! - `BuildErrorResponse::Fn(<Status>, <Message>) -> Response`: JSON error body
//!   with CORS headers; falls back to an empty `500` when the response cannot
//!   be built.
//! - `BuildCORSPreflightResponse::Fn() -> Response`: `204` CORS preflight with
//!   allowed methods, headers and max age.
//! - `BuildCachedResponse::Fn(<CacheEntry>) -> Response`: `200` response from a
//!   cached entry with its content type, cache control and validators.
//! - `GetCORSOrigins::Fn() -> &'static str`: combined custom-scheme origin
//!   list.
//!
//! ## Limits
//!
//! - Error and CORS responses share the `land://code.editor.land` origin.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// JSON error response with CORS headers.
#[path = "Response/BuildErrorResponse.rs"]
pub mod BuildErrorResponse;

/// CORS preflight response.
#[path = "Response/BuildCORSPreflightResponse.rs"]
pub mod BuildCORSPreflightResponse;

/// Response built from a cached static-asset entry.
#[path = "Response/BuildCachedResponse.rs"]
pub mod BuildCachedResponse;

/// Combined custom-scheme origin list.
#[path = "Response/GetCORSOrigins.rs"]
pub mod GetCORSOrigins;
