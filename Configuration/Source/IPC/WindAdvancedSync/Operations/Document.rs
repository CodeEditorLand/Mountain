//! # LibraryMountain::IPC::WindAdvancedSync::Operations::Document: document synchronisation operations
//!
//! Router for document sync operations; each child owns one operation.

#[path = "ApplyDocumentChange.rs"]
pub mod ApplyDocumentChange;

#[path = "SynchronizeDocuments.rs"]
pub mod SynchronizeDocuments;

#[path = "CalculateSyncStatus.rs"]
pub mod CalculateSyncStatus;

#[path = "CheckForConflicts.rs"]
pub mod CheckForConflicts;

#[path = "UpdateSyncStatus.rs"]
pub mod UpdateSyncStatus;
