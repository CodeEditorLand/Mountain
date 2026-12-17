//! # Mountain::Binary::IPC::PerformanceStatsCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetPerformanceStats`: returns application performance
//! metrics (CPU/memory, operational statistics) from
//! `AdvancedFeatures::Performance`.
//!
//! ## What it refuses
//!
//! - Collection failures propagate; serialisation failures:
//!   `"Failed to serialize performance stats: …"`.

use serde_json::{Value, to_value};
use tauri::AppHandle;

/// Get performance stats.
///
/// Retrieves current performance statistics for monitoring.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns performance stats JSON, or an error string.
///
/// # Errors
///
/// Returns an error if stats cannot be collected.
#[tauri::command]
pub async fn MountainGetPerformanceStats(
	app_handle:AppHandle,
) -> Result<Value, String> {
	let stats =
		crate::IPC::AdvancedFeatures::Performance::mountain_get_performance_stats(app_handle)
			.await?;

	to_value(&stats)
		.map_err(|e| format!("Failed to serialize performance stats: {}", e))
}
