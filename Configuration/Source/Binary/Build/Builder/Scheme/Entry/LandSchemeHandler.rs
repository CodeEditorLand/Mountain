//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::LandSchemeHandler: land:// entry point
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> Response`: delegates to the `land://` router
//!   `LandSchemeHandler::Fn`.
//!
//! ## Limits
//!
//! - Thin wrapper; routing, caching and error mapping live in the router.

/// Handles `land://` custom protocol requests by delegating to
/// `LandSchemeHandler::Fn`.
///
/// Returns the forwarded response with CORS headers, a cached response, a CORS
/// preflight response, or an error response (400, 404, 500 or 503).
pub fn Fn(request:&Request<Vec<u8>>) -> Response<Vec<u8>> {

	super::super::LandSchemeHandler::Fn(request)
}

use tauri::http::{request::Request, response::Response};
