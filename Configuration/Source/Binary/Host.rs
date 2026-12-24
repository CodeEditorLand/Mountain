//! # LibraryMountain::Binary::Host: desktop host integration
//!
//! ## Contract
//!
//! - `MUST` declare the host child modules: `Tray`, `Extension`,
//!   `SingleInstance`, `DeepLink`, `Debug` and feature-gated `DebugREPL`.
//! - Callers spell the full reverse-hierarchical path; there is no `pub use`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each surface.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// System tray integration.
pub mod Tray;

/// Extension startup and management.
pub mod Extension;

/// Single-instance lock, argv forwarding and readiness-gated delivery.
pub mod SingleInstance;

/// argv file/URI deep-link parsing, routing and runtime protocol registration.
pub mod DeepLink;

/// Debug and trace logging utilities.
pub mod Debug;

/// Feature-gated debug REPL interface.
#[cfg(feature = "DebugREPL")]
pub mod DebugREPL;
