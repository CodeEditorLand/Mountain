//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::ManualSync: manual sync operations
//!
//! ## Contract
//!
//! - `Create::Fn() -> Result<Value, String>`: starts one manual sync operation
//!   on the shared state after validating a usable store
//!   (`State::RequireStore::Fn`) and that auto-sync is off (the upstream
//!   `UserDataSyncService` `createManualSyncTask` contract); returns the
//!   operation id string.
//! - `Route(Command: &str, Arguments: &[Value]) -> Result<Value, String>`:
//!   answers the upstream `UserDataSyncServiceChannel` `manualSync/*` commands
//!   with `Arguments[0]` the operation id:
//!   - `manualSync/merge`: requires the operation and store, records the
//!     operation ran;
//!   - `manualSync/apply`: requires the operation and store, removes it from
//!     the table and updates lastSyncTime;
//!   - `manualSync/stop`: requires the operation and store, removes it;
//!   - `manualSync/dispose`: marks the operation cancelled when present (the
//!     upstream channel client's `dispose` is fire-and-forget and does not
//!     await removal), so an absent operation is a no-op rather than an error.
//!   Unknown `manualSync/*` commands return `Err` naming the command.
//! - `MUST NOT` invent merge results: the merge/apply logic is the stock
//!   engine's; Mountain only tracks the operation record.
//!
//! ## Limits
//!
//! - Operations are in the shared state only; a restart clears the table while
//!   the workbench starts no manual task across a restart either.

pub mod Create;

pub mod Merge;

pub mod Apply;

pub mod Stop;

pub mod Dispose;

pub mod Dispatch;
