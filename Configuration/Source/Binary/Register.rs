//! # LibraryMountain::Binary::Register: startup registration steps
//!
//! ## Contract
//!
//! - Declares the registration children called from
//!   `Binary::Main::AppLifecycle`: `CommandRegister`, `IPCServerRegister`,
//!   `StatusReporterRegister`, `AdvancedFeaturesRegister` and
//!   `WindSyncRegister`.
//! - Each child exposes one registration function named after its module.
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Registers native commands with the Tauri application.
pub mod CommandRegister;

/// Creates the Tauri IPC server and stores it in Tauri state.
pub mod IPCServerRegister;

/// Initialises IPC status reporting.
pub mod StatusReporterRegister;

/// Initialises IPC advanced features.
pub mod AdvancedFeaturesRegister;

/// Initialises Wind advanced sync.
pub mod WindSyncRegister;
