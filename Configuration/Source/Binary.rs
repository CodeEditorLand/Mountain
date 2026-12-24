//! # LibraryMountain::Binary: application startup layer
//!
//! ## Contract
//!
//! - `MUST` declare the startup child modules: `Main`, `Build`, `Service`,
//!   `Initialize`, `IPC`, `Register`, `Shutdown` and the `Host` category
//!   (`Tray`, `Extension`, `SingleInstance`, `DeepLink`, `Debug` and the
//!   feature-gated `DebugREPL`).
//! - Callers spell the full reverse-hierarchical path; there is no `pub use`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each surface.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Main application entry point and orchestration.
pub mod Main;

/// Tauri application builder configuration.
pub mod Build;

/// Service initialization (Vine, Cocoon, Configuration).
pub mod Service;

/// Application state initialization.
pub mod Initialize;

/// IPC command handlers bridging the frontend invoke calls to Rust.
pub mod IPC;

/// Command and service registration.
pub mod Register;

/// Graceful shutdown handling.
pub mod Shutdown;

/// Desktop host integration: tray, extension, single-instance, deep-link and
/// debug surfaces.
pub mod Host;
