//! # LibraryMountain::Binary::IPC::Process: process and health Tauri commands
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares `ProcessCommand` (ProcessPolyfill probes) and `HealthCommand`
//!   (SharedProcessProxy health probes).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command
//!   family.

/// Expose ProcessPolyfill probes for path, platform, architecture, PID,
/// environment and memory.
pub mod ProcessCommand;

/// Expose the SharedProcessProxy health probes.
pub mod HealthCommand;
