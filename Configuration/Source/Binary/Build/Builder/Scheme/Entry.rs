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
//! - `Scheme::Fn()`: idempotently initializes the static-asset cache and a
//!   default service registry when none is installed.
//!
//! ## Limits
//!
//! - The async entry point spawns an OS thread per request.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Parse a `land://` URI into domain and path.
#[path = "Entry/ParseLandURI.rs"]
pub mod ParseLandURI;

/// Synchronous `land://` entry point.
#[path = "Entry/LandSchemeHandler.rs"]
pub mod LandSchemeHandler;

/// Asynchronous `land://` entry point.
#[path = "Entry/LandSchemeHandlerAsync.rs"]
pub mod LandSchemeHandlerAsync;

/// `vscode-file://` entry point with panic capture.
#[path = "Entry/VSCodeFileSchemeHandler.rs"]
pub mod VSCodeFileSchemeHandler;

/// `vscode-webview://` entry point with panic capture.
#[path = "Entry/VSCodeWebviewSchemeHandler.rs"]
pub mod VSCodeWebviewSchemeHandler;

/// Idempotent scheme state initialization.
#[path = "Entry/Scheme.rs"]
pub mod Scheme;
