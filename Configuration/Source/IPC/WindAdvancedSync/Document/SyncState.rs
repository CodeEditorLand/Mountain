
use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};


use serde::{Deserialize, Serialize};

use tokio::time::interval;

use tauri::Manager;


use crate::{
	IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::IPC::WindAdvancedSync::Document::SyncState::Enum as SyncState;



/// Document synchronization state
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Enum {
	/// Changed locally and not yet synchronized.
	Modified,

	/// Matches the last synchronized version.
	Synced,

	/// Has an unresolved conflict.
	Conflicted,

	/// Its source is offline.
	Offline,
}
