

/// Tauri command to add document for synchronization
///
/// # Errors
/// Returns `"WindAdvancedSync not found in application state"` when the state
/// is absent, or the `AddDocument` error.
#[tauri::command]
pub async fn mountain_add_document_for_sync(
	app_handle:tauri::AppHandle,

	document_id:String,

	file_path:String,
) -> Result<(), String> {
	dev_log!("lifecycle", "Tauri command: add_document_for_sync");

	match app_handle.try_state::<Arc<WindAdvancedSync>>() {
		Some(sync) => sync.AddDocument(document_id, file_path).await,

		None => {
			Err("WindAdvancedSync not found in application state".to_string())
		},
	}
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
