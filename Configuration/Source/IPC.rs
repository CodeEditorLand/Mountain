//! # Mountain::IPC: inter-process communication
//!
//! ## What this is
//!
//! Inter-process communication for Mountain: Tauri commands, Wind sync, Air
//! daemon client and Sky event emission, declaring `Common`,
//! `TauriIPCServer`, `AdvancedFeatures`, `Cancellation` (correlation-id
//! cooperative cancellation), `ConfigurationBridge`, `StatusReporter`,
//! `WindAdvancedSync`, `WindServiceAdapters`, `DevLog`, `SkyEmit`,
//! `URIComponents` and `WindServiceHandlers`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   surfaces.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Common;

pub mod TauriIPCServer;

pub mod AdvancedFeatures;

/// Correlation-id based cooperative cancellation shared by the invoke path
/// (`mountain_ipc_invoke`) and the envelope path
/// (`mountain_ipc_receive_message`).
pub mod Cancellation;

pub mod ConfigurationBridge;

pub mod StatusReporter;

pub mod WindAdvancedSync;

pub mod WindServiceAdapters;

#[macro_use]
pub mod DevLog;

pub mod SkyEmit;

pub mod URIComponents;

pub mod WindServiceHandlers;
