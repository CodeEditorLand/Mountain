//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::Sync: synchronization loops
//!
//! Router for the running synchronization loops; each child owns one method
//! group.

#[path = "StartSynchronization.rs"]
pub mod StartSynchronization;

#[path = "SynchronizeDocuments.rs"]
pub mod SynchronizeDocuments;

#[path = "SynchronizeUIState.rs"]
pub mod SynchronizeUIState;

#[path = "BroadcastRealTimeUpdates.rs"]
pub mod BroadcastRealTimeUpdates;

use super::super::*;
