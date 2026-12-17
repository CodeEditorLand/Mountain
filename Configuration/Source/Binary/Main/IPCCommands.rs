//! # Mountain::Binary::Main::IPCCommands: IPC command index
//!
//! ## What this is
//!
//! Organizational shim for the IPC command layer: all Tauri IPC commands now
//! live in the atomic modules under `Binary/IPC/` (workbench configuration,
//! IPC messaging, Wind desktop, configuration sync/status/data, IPC status,
//! performance/cache stats, collaboration, document sync, subscriptions), each
//! returning `Result<serde_json::Value, String>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it declares no children and holds no definitions.

// Note: All Tauri IPC commands are now in the atomic command modules
// in Binary/IPC/*.rs. This module is kept for organizational purposes.
//
// Command modules:
// - WorkbenchConfigurationCommand
// - MessageReceiveCommand
// - StatusGetCommand
// - InvokeCommand
// - WindConfigurationCommand
// - ConfigurationUpdateCommand
// - ConfigurationSyncCommand
// - ConfigurationStatusCommand
// - ConfigurationDataCommand
// - IPCStatusCommand
// - IPCStatusHistoryCommand
// - IPCStatusReportingStartCommand
// - PerformanceStatsCommand
// - CollaborationSessionCommand
// - DocumentSyncCommand
// - UpdateSubscriptionCommand
// - CacheStatsCommand
