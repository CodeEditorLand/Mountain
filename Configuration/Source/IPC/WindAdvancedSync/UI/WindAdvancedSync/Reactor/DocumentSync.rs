//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync: document-sync reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed document-sync commands: `AddDocument`,
//!   `RecordAppliedChange`, `UpdateSyncStatus` and `SyncTick`.
//! - `DocumentSyncReactor::DocumentSyncReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the document-sync aggregate
//!   (`synchronized_documents`, `pending_changes`, `last_sync_time`,
//!   `sync_status`) after start.
//! - `Handle::Handle`: cheaply cloneable handle. Queries borrow the latest
//!   immutable `Arc<DocumentSynchronization>` snapshot from `Reactor::Latest`;
//!   mutations are sent to the owning actor and awaited.
//! - `Handle::Handle::new` builds the empty aggregate without spawning a task,
//!   so it is safe outside a Tokio runtime; the actor starts lazily once on the
//!   first command.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - Snapshots are whole-aggregate immutable values; a write publishes a new
//!   `Arc<DocumentSynchronization>` rather than mutating readers' snapshots.

pub mod Command;

pub mod DocumentSyncReactor;

pub mod Handle;
