//! Inter-process communication for Mountain: Tauri commands, Wind sync,
//! Air daemon client, and Sky event emission.

pub mod Common;

#[path = "TauriIPCServer.rs"]
pub mod TauriIPCServer_Old;

pub mod AdvancedFeatures;

/// Correlation-id based cooperative cancellation shared by the invoke path
/// (`mountain_ipc_invoke`) and the envelope path
/// (`mountain_ipc_receive_message`).
pub mod Cancellation;

#[path = "ConfigurationBridge.rs"]
pub mod ConfigurationBridge;

pub mod StatusReporter;

#[path = "WindAdvancedSync.rs"]
pub mod WindAdvancedSync;

pub mod WindServiceAdapters;

pub mod DevLog;

pub mod SkyEmit;

pub mod URIComponents;

pub mod WindServiceHandlers;
