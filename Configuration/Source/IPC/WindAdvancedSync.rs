//! # LibraryMountain::IPC::WindAdvancedSync: document and UI-state sync state
//!
//! ## Contract
//!
//! - `MUST` declare the `Document` category (`SyncStatus`, `SyncState`,
//!   `ChangeType`, `SynchronizedDocument`, `DocumentChange`,
//!   `DocumentSynchronization`), the `UI` category (`RealTimeUpdate`,
//!   `RealTimeUpdateManager`, `ViewState`, `GridLayout`, `LayoutState`,
//!   `UIStateSynchronization`, `WindAdvancedSync`), the `Commands` category
//!   (the three `mountain_*` commands and `InitializeWindAdvancedSync`) and
//!   the `Operations` category (`ApplyDocumentChange`,
//!   `BroadcastRealTimeUpdates`, `BroadcastUpdates`, `CalculateSyncStatus`,
//!   `CheckForConflicts`, `New`, `StartPerformanceMonitoring`,
//!   `StartSyncTask`, `SynchronizeDocuments`, `UpdateSyncStatus`).
//! - `new(runtime:Arc<ApplicationRunTime>) -> WindAdvancedSync`: delegates to
//!   `New::Fn`.
//! - `initialize(&self) -> Result<(), String>`: starts the sync task and the
//!   performance monitor, then returns `Ok(())`.
//! - `AddDocument(&self, document_id:String, file_path:String) -> Result<(),
//!   String>`: stores a `Synced` document at version 1 with an empty
//!   `content_hash`.
//! - `SubscribeToUpdates(&self, Target:String, subscriber:String) -> Result<(),
//!   String>`: appends `subscriber` to `Target`'s list.
//! - `QueueUpdate(&self, update:RealTimeUpdate) -> Result<(), String>`: pushes
//!   `update` onto `UpdateQueue` and stamps `LastBroadcast` in seconds.
//! - `GetSyncStatus(&self) -> SyncStatus` and `GetCurrentUIState(&self) ->
//!   UIStateSynchronization`: clone the stored state.
//! - `StartSynchronization(self: Arc<Self>) -> Result<(), String>`: spawns the
//!   document-sync (`SynchronizeDocuments`), UI-state (`SynchronizeUIState`)
//!   and real-time update (`BroadcastRealTimeUpdates`) loops as background
//!   tasks and returns `Ok(())`.
//! - `RegisterCommands(_app:&mut tauri::App) -> Result<(), Box<dyn Error>>`:
//!   logs and returns `Ok(())` without registering a command.
//! - `InitializeWindAdvancedSync(app_handle:&tauri::AppHandle,
//!   runtime:Arc<ApplicationRunTime>) -> Result<(), String>`: manages a new
//!   `WindAdvancedSync` in app state and spawns `StartSynchronization`.
//! - `MUST` keep the `mountain_add_document_for_sync`,
//!   `mountain_get_sync_status` and `mountain_subscribe_to_updates` command
//!   names because Wind invokes them by that wire name.
//! - Refuses a missing `Arc<WindAdvancedSync>` in app state with
//!   `"WindAdvancedSync not found in application state"` (mechanism: `match` on
//!   `try_state`).
//!
//! ## Limits
//!
//! - The three sync loops run until the process exits; no stop handle is
//!   returned. `BroadcastRealTimeUpdates` is a no-op while no subscriber is
//!   registered, and `SynchronizeUIState` only re-reads Mountain's own UI state
//!   (Wind pushes UI state through the update queue).
//! - `RegisterCommands` registers nothing; the commands are registered by the
//!   Tauri handler list.
//! - A poisoned mutex is recovered by taking the inner guard (`Locked`), so a
//!   panic while locked does not surface as an error.
//! - `InitializeWindAdvancedSync` returns `Ok(())` even when the spawned
//!   `StartSynchronization` fails; the failure is only logged.
//!
//! Cohesive mechanism: the state types, `WindAdvancedSync`, the three Tauri
//! commands and `InitializeWindAdvancedSync` share one document, UI and
//! update state machine.




pub mod Commands;

pub mod Document;

pub mod UI;

pub mod Operations;
