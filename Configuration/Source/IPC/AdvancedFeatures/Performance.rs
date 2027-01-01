//! # LibraryMountain::IPC::AdvancedFeatures::Performance: performance stats command
//!
//! ## Contract
//!
//! - `mountain_get_performance_stats(<AppHandle>) -> Result<PerformanceStats,
//!   String>`: returns the cumulative `PerformanceStats` from the `Features`
//!   app state after refreshing `connection_uptime` and `last_update`.
//! - Refuses a missing `Features` state with the error `"AdvancedFeatures not
//!   found in application state"` (mechanism: `match` on `try_state`).
//!
//! ## Limits
//!
//! - The snapshot is a clone taken at call time.

/// Return the current performance stats from the managed `Features` state.
#[tauri::command]
pub async fn mountain_get_performance_stats(
	app_handle:tauri::AppHandle,
) -> Result<PerformanceStats, String> {

	dev_log!("lifecycle", "Tauri command: get_performance_stats");

	match app_handle.try_state::<Features>() {
		Some(features) => features.GetPerformanceStats().await,

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		Features::AdvancedFeaturesFeatures as Features,
		PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	},
	dev_log,
};
