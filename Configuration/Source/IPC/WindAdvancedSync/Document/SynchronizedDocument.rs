


/// Single synchronized document
#[derive(Clone, Debug)]
pub struct Struct {
	/// Stable document identifier and map key.
	pub document_id:String,

	/// Path of the synchronized file.
	pub file_path:String,

	/// Unix timestamp in seconds of the last modification.
	pub last_modified:u64,

	/// Hash of the synchronized content; empty for a newly added document.
	pub content_hash:String,

	/// Current synchronization state.
	pub sync_state:SyncState,

	/// Document version; `AddDocument` starts at 1.
	pub version:u32,
}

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

use crate::IPC::WindAdvancedSync::Document::SynchronizedDocument::Struct as SynchronizedDocument;
