//! # LibraryMountain::IPC::WindAdvancedSync::Document::SynchronizedDocument: single synchronized document

/// Single synchronized document
#[derive(Clone, Debug)]
pub struct DocumentSynchronizedDocument {
	/// Stable document identifier and map key.
	pub document_id: String,

	/// Path of the synchronized file.
	pub file_path: String,

	/// Unix timestamp in seconds of the last modification.
	pub last_modified: u64,

	/// Hash of the synchronized content; empty for a newly added document.
	pub content_hash: String,

	/// Current synchronization state.
	pub sync_state: SyncState,

	/// Document version; `AddDocument` starts at 1.
	pub version: u32,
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
		WindAdvancedSync::Document::{
			SyncState::DocumentSyncState as SyncState,
			SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
