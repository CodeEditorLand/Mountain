//! # Mountain::IPC::AdvancedFeatures::Performance
//!
//! ## What this is
//!
//! Tauri command `mountain_get_performance_stats`: returns the cumulative
//! `PerformanceStats::Struct` from the `Features` app state.
//!
//! ## What it refuses
//!
//! - Missing `Features` state: returns the error `"AdvancedFeatures not found
//!   in application state"`.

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
		Some(features) => features.get_performance_stats().await,

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}
