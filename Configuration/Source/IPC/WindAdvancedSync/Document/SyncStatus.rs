//! # LibraryMountain::IPC::WindAdvancedSync::Document::SyncStatus: synchronization status

/// Synchronization status
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct DocumentSyncStatus {
	/// Number of tracked documents.
	pub total_documents: u32,

	/// Documents in `SyncState::Synced`.
	pub synced_documents: u32,

	/// Documents in `SyncState::Conflicted`.
	pub conflicted_documents: u32,

	/// Documents in `SyncState::Offline`.
	pub offline_documents: u32,

	/// Last sync duration in milliseconds; `CalculateSyncStatus` leaves it
	/// `0`.
	pub last_sync_duration_ms: u64,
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
			SyncStatus::DocumentSyncStatus as SyncStatus,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
