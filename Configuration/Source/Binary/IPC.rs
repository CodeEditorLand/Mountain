//! # LibraryMountain::Binary::IPC: frontend Tauri command surface
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! ## Contract
//!
//! - Declares the `#[tauri::command]` handler modules exposed to the frontend;
//!   each child owns one command or command family.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its command.

/// Build and return the initial Sky sandbox configuration as JSON.
pub mod WorkbenchConfigurationCommand;

/// Receive and process a JSON IPC message from Wind.
pub mod MessageReceiveCommand;

/// Return the current IPC server status.
pub mod StatusGetCommand;

/// Forward a correlated method invocation to the Wind service handlers.
pub mod InvokeCommand;

/// Return the Wind desktop configuration for frontend initialisation.
pub mod WindConfigurationCommand;

/// Apply configuration updates from Wind.
pub mod ConfigurationUpdateCommand;

/// Trigger configuration synchronisation across sources.
pub mod ConfigurationSyncCommand;

/// Return the current configuration status, validation and pending changes.
pub mod ConfigurationStatusCommand;

/// Load and save Wind configuration data.
pub mod ConfigurationDataCommand;

/// Return the current IPC server status and metrics.
pub mod IPCStatusCommand;

/// Return historical IPC status data.
pub mod IPCStatusHistoryCommand;

/// Start periodic IPC status reporting at a 60-second interval.
pub mod IPCStatusReportingStartCommand;

/// Return application performance statistics.
pub mod PerformanceStatsCommand;

/// Create a collaboration session or list existing sessions.
pub mod CollaborationSessionCommand;

/// Register documents for sync and return sync status.
pub mod DocumentSyncCommand;

/// Register an update subscription for a subscriber.
pub mod UpdateSubscriptionCommand;

/// Return cache hit/miss and memory statistics.
pub mod CacheStatsCommand;

/// Expose ProcessPolyfill probes for path, platform, architecture, PID,
/// environment and memory.
pub mod ProcessCommand;

/// Expose the SharedProcessProxy health probes.
pub mod HealthCommand;

/// Open, list or close all workspace folders.
pub mod WorkSpaceFolderCommand;

/// Forward a renderer dev-log entry to Mountain's dev-log sink.
pub mod RenderDevLogCommand;

/// Subscribe to Vine notification broadcasts and query the subscriber count.
pub mod VineSubscribeCommand;
