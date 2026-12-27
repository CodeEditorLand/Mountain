//! # LibraryMountain::Binary::Build::Builder::Scheme::Handlers: scheme entry points and handlers
//!
//! Router for the URI entry points, `land://` router and asset resolvers; each
//! child owns one handler module.

/// Generated asset-table lookups (MIME rows and policy flags).
#[path = "AssetTable.rs"]
pub mod AssetTable;

/// Decompressed embedded-asset cache shared by the asset resolvers.
#[path = "Embedded_Cache.rs"]
pub mod Embedded_Cache;

/// Public scheme entry points and URI parsing.
#[path = "Entry.rs"]
pub mod Entry;

/// Local HTTP forwarding to a registered service.
#[path = "ForwardHTTPRequest.rs"]
pub mod ForwardHTTPRequest;

/// `land://` request router.
#[path = "LandSchemeHandler.rs"]
pub mod LandSchemeHandler;

/// Extension to MIME lookup.
#[path = "MIMEFromExtension.rs"]
pub mod MIMEFromExtension;

/// Raw HTTP response parser.
#[path = "ParseHTTPResponse.rs"]
pub mod ParseHTTPResponse;

/// `vscode-file://` asset resolver.
#[path = "VSCodeFileSchemeHandlerInner.rs"]
pub mod VSCodeFileSchemeHandlerInner;

/// `vscode-webview://` asset resolver.
#[path = "VSCodeWebviewSchemeHandlerInner.rs"]
pub mod VSCodeWebviewSchemeHandlerInner;
