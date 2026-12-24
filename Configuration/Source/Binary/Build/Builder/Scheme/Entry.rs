//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry: public scheme entry points
//!
//! ## Contract
//!
//! - `ParseLandURI::Fn(<URI>) -> Result<(String, String), String>`: splits a
//!   `land://` URI into domain and path; refuses a URI without the `land://`
//!   prefix (mechanism: `Result`).
//! - `LandSchemeHandler::Fn(<Request>) -> Response`: delegates to
//!   `LandSchemeHandler::Fn` (the `land://` router).
//! - `LandSchemeHandlerAsync::Fn(<Context>, <Request>, <Responder>)`: spawns a
//!   thread that answers through `LandSchemeHandler::Fn`.
//! - `VSCodeFileSchemeHandler::Fn(<AppHandle>, <Request>) -> Response`: catches
//!   panics from `VSCodeFileSchemeHandlerInner::Fn` as `500` responses.
//! - `VSCodeWebviewSchemeHandler::Fn(<AppHandle>, <Request>) -> Response`:
//!   catches panics from `VSCodeWebviewSchemeHandlerInner::Fn` as `500`
//!   responses.
//! - `Scheme::Fn()`: no-op placeholder.
//!
//! ## Limits
//!
//! - The async entry point spawns an OS thread per request.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parse a `land://` URI into domain and path.
pub mod ParseLandURI;

/// Synchronous `land://` entry point.
pub mod LandSchemeHandler;

/// Asynchronous `land://` entry point.
pub mod LandSchemeHandlerAsync;

/// `vscode-file://` entry point with panic capture.
pub mod VSCodeFileSchemeHandler;

/// `vscode-webview://` entry point with panic capture.
pub mod VSCodeWebviewSchemeHandler;

/// No-op scheme initialization placeholder.
pub mod Scheme;
