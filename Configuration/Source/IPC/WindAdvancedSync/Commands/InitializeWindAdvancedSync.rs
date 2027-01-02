//! # LibraryMountain::IPC::WindAdvancedSync::Commands::InitializeWindAdvancedSync: initialize Wind advanced synchronization

/// Initialize Wind advanced synchronization
pub fn Fn(
	app_handle: &tauri::AppHandle,

	runtime: Arc<ApplicationRunTime>,
) -> Result<(), String> {
	dev_log!("lifecycle", "Initializing Wind advanced synchronization");

	let sync = Arc::new(WindAdvancedSync::new(runtime));

	// Store in application state
	app_handle.manage(sync.clone());

	// Start synchronization
	let sync_clone = sync.clone();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match sync_clone.StartSynchronization().await {
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [WindAdvancedSync] Failed to start \
					 synchronization: {}",
						e
					);
				},

				Ok(_) => {},
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(())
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
