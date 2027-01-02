//! # LibraryMountain::IPC::WindAdvancedSync::Document::SyncState: document synchronization state

/// Document synchronization state
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DocumentSyncState {
	/// Changed locally and not yet synchronized.
	Modified,

	/// Matches the last synchronized version.
	Synced,

	/// Has an unresolved conflict.
	Conflicted,

	/// Its source is offline.
	Offline,
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::Document::SyncState::DocumentSyncState as SyncState,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
