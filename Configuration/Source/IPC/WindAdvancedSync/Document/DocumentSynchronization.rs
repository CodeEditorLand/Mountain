


/// Document synchronization state
pub struct Struct {
	/// Tracked documents keyed by document id.
	pub synchronized_documents:HashMap<String, SynchronizedDocument>,

	/// Queued changes per document id.
	pub pending_changes:HashMap<String, Vec<DocumentChange>>,

	/// Unix timestamp in seconds of the last sync tick.
	pub last_sync_time:u64,

	/// Aggregate status snapshot.
	pub sync_status:SyncStatus,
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

use crate::IPC::WindAdvancedSync::Document::SyncStatus::Struct as SyncStatus;

use crate::IPC::WindAdvancedSync::Document::SynchronizedDocument::Struct as SynchronizedDocument;

use crate::IPC::WindAdvancedSync::Document::DocumentChange::Struct as DocumentChange;

use crate::IPC::WindAdvancedSync::Document::DocumentSynchronization::Struct as DocumentSynchronization;
