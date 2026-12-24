

/// Initialize Wind advanced synchronization
pub fn Fn(
	app_handle:&tauri::AppHandle,

	runtime:Arc<ApplicationRunTime>,
) -> Result<(), String> {
	dev_log!("lifecycle", "Initializing Wind advanced synchronization");

	let sync = Arc::new(WindAdvancedSync::new(runtime));

	// Store in application state
	app_handle.manage(sync.clone());

	// Start synchronization
	let sync_clone = sync.clone();

	tokio::spawn(async move {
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
	});

	Ok(())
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

use crate::IPC::WindAdvancedSync::UI::WindAdvancedSync::Struct as WindAdvancedSync;
