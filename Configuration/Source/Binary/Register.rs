//! # Mountain::Binary::Register: startup registration steps
//!
//! ## What this is
//!
//! Startup registration steps invoked from `Binary::Main::AppLifecycle`:
//! `CommandRegister` (Tauri invoke handlers), `IPCServerRegister` (internal
//! IPC socket), `StatusReporterRegister` (background reporter task),
//! `AdvancedFeaturesRegister` (feature flags/handlers) and `WindSyncRegister`
//! (desktop config sync), each exposing a single `Fn()` entry point.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Register all `#[tauri::command]` handlers with the Tauri invoke handler.
pub mod CommandRegister;

/// Bind and start the internal IPC server socket.
pub mod IPCServerRegister;

/// Attach the background status-reporter task to the Tokio runtime.
pub mod StatusReporterRegister;

/// Register advanced feature flags and capability handlers.
pub mod AdvancedFeaturesRegister;

/// Register the Wind desktop configuration sync task.
pub mod WindSyncRegister;
