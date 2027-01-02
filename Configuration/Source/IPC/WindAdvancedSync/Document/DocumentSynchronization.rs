//! # LibraryMountain::IPC::WindAdvancedSync::Document::DocumentSynchronization: document synchronization state

/// Document synchronization state
#[derive(Clone)]
pub struct DocumentDocumentSynchronization {
	/// Tracked documents keyed by document id.
	pub synchronized_documents: BBTreeMap<String, SynchronizedDocument>,

	/// Queued changes per document id.
	pub pending_changes: BBTreeMap<String, Vec<DocumentChange>>,

	/// Unix timestamp in seconds of the last sync tick.
	pub last_sync_time: u64,

	/// Aggregate status snapshot.
	pub sync_status: SyncStatus,
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use tokio::time::interval;
use tauri::Manager;
use bbtree::unsync::BBTreeMap;

use crate::{
	IPC::{
		AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
		WindAdvancedSync::Document::{
			DocumentChange::DocumentDocumentChange as DocumentChange,
			DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
			SyncStatus::DocumentSyncStatus as SyncStatus,
			SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
