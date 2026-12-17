//! # Mountain::Binary: application startup layer
//!
//! ## What this is
//!
//! Main entry point and initialisation layer for the Mountain desktop app,
//! declaring `Main` (entry + orchestration), `Build` (Tauri builder config),
//! `Register` (commands/services), `Service` (Vine, Cocoon, Configuration),
//! `Initialize`, `IPC`, `Tray`, `Extension`, `Shutdown`, `Debug` and
//! `DebugREPL` (feature-gated); callers spell the full reverse-hierarchical
//! path, no `pub use`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   surface.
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

#[cfg(feature = "DebugREPL")]
pub mod DebugREPL;
