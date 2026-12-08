//! `mountain_get_performance_stats` Tauri command - returns
//! the cumulative `PerformanceStats::Struct`.

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		Features::Struct as Features,
		PerformanceStats::Struct as PerformanceStats,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_performance_stats(
	app_handle:tauri::AppHandle,
) -> Result<PerformanceStats, String> {
	dev_log!("lifecycle", "Tauri command: get_performance_stats");

	match app_handle.try_state::<Features>() {
	Some(features) => {
			features.get_performance_stats().await
	
	},

	None => {
			Err("AdvancedFeatures not found in application state".to_string())
	
	}}
}
