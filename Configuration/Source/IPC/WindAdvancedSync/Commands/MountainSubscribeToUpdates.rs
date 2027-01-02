//! # LibraryMountain::IPC::WindAdvancedSync::Commands::MountainSubscribeToUpdates: tauri command to subscribe to updates

/// Tauri command to subscribe to updates
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent, or the `SubscribeToUpdates` error.
#[tauri::command]
pub async fn mountain_subscribe_to_updates(
	app_handle: tauri::AppHandle,

	Target: String,

	subscriber: String,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: subscribe_to_updates");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => sync.SubscribeToUpdates(Target, subscriber).await,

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
		WindAdvancedSync::UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
