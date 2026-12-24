//! # LibraryMountain::Binary::Build::Builder: Tauri builder and plugin surfaces
//!
//! ## Contract
//!
//! - `MUST` declare `TauriBuild`, `WindowBuild`, `LoggingPlugin`,
//!   `LocalhostPlugin`, `Scheme` and `ServiceRegistry`.
//! - `WindowBuild` is compiled only with the `RouteWindow` feature.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each builder,
//!   plugin, scheme handler and registry.

/// Construct and return the configured `tauri::Builder`.
pub mod TauriBuild;

/// Configure and create the primary application window.
#[cfg(feature = "RouteWindow")]
pub mod WindowBuild;

/// Tauri logging plugin builder with Stdout, log-file and Webview targets.
pub mod LoggingPlugin;

/// Tauri plugin serving workbench assets over localhost with CORS and MIME
/// overrides.
pub mod LocalhostPlugin;

/// Custom URI scheme handlers for `land://`, `vscode-file://` and
/// `vscode-webview://`.
pub mod Scheme;

/// Service registry: maps service identifiers to their factory functions.
pub mod ServiceRegistry;
