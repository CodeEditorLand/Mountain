//! # LibraryMountain::Binary::Build: Tauri builder and plugin configuration
//!
//! ## Contract
//!
//! - `MUST` declare the builder configuration modules: `TauriBuild`,
//!   `WindowBuild`, `LoggingPlugin`, `LocalhostPlugin`, `Scheme`,
//!   `ServiceRegistry`, `DNSCommands` (only with the `MistDNS` feature),
//!   `CertificateManager`, `Telemetry` and `AppMenu`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each builder,
//!   plugin, scheme handler and command group.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

/// Tauri commands and resolver for DNS lookups.
#[cfg(feature = "MistDNS")]
pub mod DNSCommands;

/// TLS certificate manager: CA generation and keyring storage, server
/// certificate cache and renewal.
pub mod CertificateManager;

/// Debug-only compile-time OTLP telemetry constants and env hydration.
pub mod Telemetry;

/// macOS app menu override - removes Undo/Redo so Cmd+Z reaches Monaco.
pub mod AppMenu;
