//! # LibraryMountain::Binary: application startup layer
//!
//! ## Contract
//!
//! - `MUST` declare the startup child modules: `Main`, `Build`, `Register`,
//!   `Service`, `Initialize`, `IPC`, `Tray`, `Extension`, `Shutdown`, `Debug`,
//!   `SingleInstance`, `DeepLink` and feature-gated `DebugREPL`.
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

/// Command and service registration.
pub mod Register;

/// Service initialization (Vine, Cocoon, Configuration).
pub mod Service;

/// Application state initialization.
pub mod Initialize;

/// IPC command handlers bridging the frontend invoke calls to Rust.
pub mod IPC;

/// System tray integration.
pub mod Tray;

/// Extension startup and management.
pub mod Extension;

/// Graceful shutdown handling.
pub mod Shutdown;

/// Debug and trace logging utilities.
pub mod Debug;

/// Single-instance lock, argv forwarding and readiness-gated delivery.
pub mod SingleInstance;

/// argv file/URI deep-link parsing, routing and runtime protocol registration.
pub mod DeepLink;

/// Feature-gated debug REPL interface.
#[cfg(feature = "DebugREPL")]
pub mod DebugREPL;
