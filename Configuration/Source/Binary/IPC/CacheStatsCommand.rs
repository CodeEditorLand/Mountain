//! # Mountain::Binary::IPC::CacheStatsCommand
//!
//! ## What this is
//!
//! Tauri command `MountainGetCacheStats`: returns cache performance statistics
//! (hit/miss rates, memory usage) from `AdvancedFeatures::Cache`.
//!
//! ## What it refuses
//!
//! - Collection failures propagate; serialisation failures:
//!   `"Failed to serialize cache stats: …"`.

use serde_json::{Value, to_value};
use tauri::AppHandle;

/// Get cache stats.
///
/// Retrieves cache performance statistics for monitoring.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
///
/// # Returns
///
/// Returns cache stats JSON, or an error string.
///
/// # Errors
///
/// Returns an error if stats cannot be collected.
#[tauri::command]
pub async fn MountainGetCacheStats(
	app_handle:AppHandle,
) -> Result<Value, String> {
	let stats = crate::IPC::AdvancedFeatures::Cache::mountain_get_cache_stats(
		app_handle,
	)
	.await?;

	to_value(&stats)
		.map_err(|e| format!("Failed to serialize cache stats: {}", e))
}
