//! # LibraryMountain::Binary::IPC::Status: status and metrics Tauri commands
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the status command modules: `StatusGetCommand`,
//!   `IPCStatusCommand`, `IPCStatusHistoryCommand`,
//!   `IPCStatusReportingStartCommand`, `PerformanceStatsCommand` and
//!   `CacheStatsCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Return the current IPC server status.
pub mod StatusGetCommand;

/// Return the current IPC server status and metrics.
pub mod IPCStatusCommand;

/// Return historical IPC status data.
pub mod IPCStatusHistoryCommand;

/// Start periodic IPC status reporting at a 60-second interval.
pub mod IPCStatusReportingStartCommand;

/// Return application performance statistics.
pub mod PerformanceStatsCommand;

/// Return cache hit/miss and memory statistics.
pub mod CacheStatsCommand;
