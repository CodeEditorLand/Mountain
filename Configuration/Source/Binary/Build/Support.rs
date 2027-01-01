//! # LibraryMountain::Binary::Build::Support: build-time support surfaces
//!
//! ## Contract
//!
//! - `MUST` declare `DNSCommands` (only with the `MistDNS` feature),
//!   `CertificateManager`, `Telemetry`, `AppMenu`, `WebviewNative` and
//!   `BundleInfoPlist`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each support
//!   surface.

/// Tauri commands and resolver for DNS lookups.
#[cfg(feature = "MistDNS")]
pub mod DNSCommands;

/// TLS certificate manager: CA generation and keyring storage, server
/// certificate cache and renewal.
pub mod CertificateManager;

/// Debug-only compile-time OTLP telemetry constants and env hydration.
pub mod Telemetry;

/// Native application menu owner: renderer-driven Tauri menubar (macOS,
/// Windows, Linux) with menu clicks relayed to the stock workbench commands.
pub mod AppMenu;

/// Native WebView shell policy - disables browser accelerators, context menus,
/// zoom hotkeys and gates DevTools so VS Code owns every shortcut and menu.
pub mod WebviewNative;

/// macOS app-bundle `Info.plist` `CFBundleURLTypes` fragment and merge helper
/// for the configured deep-link schemes.
pub mod BundleInfoPlist;
