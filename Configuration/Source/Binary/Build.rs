//! # Mountain::Binary::Build: Tauri builder and plugin configuration
//!
//! ## What this is
//!
//! Builder and plugin configuration functions, each sub-module owning one
//! plugin, scheme handler or command group with a single `Fn()`/`Plugin()`
//! entry point consumed by `Binary::Main::AppLifecycle`: `TauriBuild`,
//! `WindowBuild`, `LoggingPlugin`, `LocalhostPlugin`, `Scheme` (`vscode-file://`,
//! `tauri://`, `land://`), `ServiceRegistry`, `DNSCommands`,
//! `CertificateManager`, `PostHogPlugin` and `AppMenu` (removes Undo/Redo so
//! Cmd+Z reaches Monaco).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   configuration.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Construct and return the configured `tauri::Builder`.
pub mod TauriBuild;

/// Configure and create the primary application window.
pub mod WindowBuild;

/// Tauri plugin that routes all log events to the native trace sink.
pub mod LoggingPlugin;

/// Tauri plugin that proxies `localhost:` scheme requests to the IPC server.
pub mod LocalhostPlugin;

/// Custom URI scheme handlers for `vscode-file://`, `tauri://`, `land://`.
pub mod Scheme;

/// Service registry: maps service identifiers to their factory functions.
pub mod ServiceRegistry;

/// Tauri commands and resolver for DNS lookups.
pub mod DNSCommands;

/// TLS certificate lifecycle management (generation, renewal, trust store).
pub mod CertificateManager;

/// PostHog analytics plugin (opt-in telemetry event forwarding).
pub mod PostHogPlugin;

/// macOS app menu override - removes Undo/Redo so Cmd+Z reaches Monaco.
pub mod AppMenu;
