/// Document synchronization state
#[derive(Clone)]
pub struct Struct {
	/// Tracked documents keyed by document id.
	pub synchronized_documents:BBTreeMap<String, SynchronizedDocument>,

	/// Queued changes per document id.
	pub pending_changes:BBTreeMap<String, Vec<DocumentChange>>,

	/// Unix timestamp in seconds of the last sync tick.
	pub last_sync_time:u64,

	/// Aggregate status snapshot.
	pub sync_status:SyncStatus,
}

use std::{sync::{Arc, Mutex}, time::{Duration, SystemTime}};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
		WindAdvancedSync::Document::{
			DocumentChange::Struct as DocumentChange,
			DocumentSynchronization::Struct as DocumentSynchronization,
			SyncStatus::Struct as SyncStatus,
			SynchronizedDocument::Struct as SynchronizedDocument,
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
