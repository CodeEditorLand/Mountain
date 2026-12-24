//! # LibraryMountain::IPC::WindAdvancedSync::Operations: Wind advanced sync operations
//!
//! ## Categories
//!
//! - `Document` groups document synchronisation operations:
//!   `ApplyDocumentChange`, `SynchronizeDocuments`, `CalculateSyncStatus`,
//!   `CheckForConflicts` and `UpdateSyncStatus`.
//! - `Updates` groups broadcast operations: `BroadcastRealTimeUpdates` and
//!   `BroadcastUpdates`.
//! - `Tasks` groups setup and background task operations: `New`,
//!   `StartPerformanceMonitoring` and `StartSyncTask`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Operations::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Document;

pub mod Updates;

pub mod Tasks;

pub use Document::*;

pub use Updates::*;

pub use Tasks::*;
