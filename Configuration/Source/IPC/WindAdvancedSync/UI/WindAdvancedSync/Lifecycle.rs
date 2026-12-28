//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle: advanced sync lifecycle methods
//!
//! ## Categories
//!
//! - `Control` groups construction, initialization and task control: `New`,
//!   `Initialize`, `StartSyncTask`, `StartPerformanceMonitoring`,
//!   `RegisterCommands` and `CloneSync`.
//! - `Sync` groups the running synchronization loops: `StartSynchronization`,
//!   `SynchronizeDocuments`, `SynchronizeUIState` and
//!   `BroadcastRealTimeUpdates`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lifecycle::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Control;

pub mod Sync;

pub use Control::*;

pub use Sync::*;
