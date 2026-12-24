//! # LibraryMountain::Binary::Build: Tauri builder and plugin configuration
//!
//! ## Contract
//!
//! - `MUST` declare the builder configuration categories: `Builder` (the Tauri
//!   builder, window, plugins, URI scheme handlers and service registry) and
//!   `Support` (the Mist DNS commands, TLS certificate manager, telemetry
//!   constants and macOS app menu).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers own their
//!   children.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tauri builder, window construction, plugins, URI scheme handlers and the
/// local service registry.
pub mod Builder;

/// Mist DNS commands, TLS certificate management, telemetry and app menu.
pub mod Support;
