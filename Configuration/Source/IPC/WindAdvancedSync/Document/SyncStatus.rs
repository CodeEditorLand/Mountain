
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

use crate::IPC::WindAdvancedSync::Document::SyncStatus::Struct as SyncStatus;



/// Synchronization status
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Struct {
	/// Number of tracked documents.
	pub total_documents:u32,

	/// Documents in `SyncState::Synced`.
	pub synced_documents:u32,

	/// Documents in `SyncState::Conflicted`.
	pub conflicted_documents:u32,

	/// Documents in `SyncState::Offline`.
	pub offline_documents:u32,

	/// Last sync duration in milliseconds; `CalculateSyncStatus` leaves it
	/// `0`.
	pub last_sync_duration_ms:u64,
}
