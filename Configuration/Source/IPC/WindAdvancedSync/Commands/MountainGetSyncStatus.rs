//! # LibraryMountain::IPC::WindAdvancedSync::Commands::MountainGetSyncStatus: tauri command to get sync status

/// Tauri command to get sync status
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent.
#[tauri::command]
pub async fn mountain_get_sync_status(
	app_handle: tauri::AppHandle,
) -> Result<SyncStatus, String> {
	dev_log!("lifecycle", "Tauri command: get_sync_status");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => Ok(sync.GetSyncStatus().await),

		None => {
			Err("WindAdvancedSync not found in application state".to_string())
		},
	}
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
		WindAdvancedSync::{
			Document::SyncStatus::DocumentSyncStatus as SyncStatus,
			UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
