//! # LibraryMountain::Binary::IPC::Status::CacheStatsCommand: cache statistics command
//!
//! ## Contract
//!
//! - `MountainGetCacheStats(app_handle) -> Result<Value, String>`: returns
//!   cache hit/miss and memory statistics from `AdvancedFeatures::Cache`.
//! - Refuses collection and serialisation failures with error strings
//!   (mechanism: `Result`, `M!` `Context`).
//!
//! ## Limits
//!
//! - Reports the cache's own statistics; it does not validate or reshape them…

/// Returns cache hit/miss and memory statistics for monitoring.
///
/// # Errors
///
/// Returns an error if the statistics cannot be collected or serialised.
#[tauri::command]
pub async fn MountainGetCacheStats(
	app_handle:AppHandle,
) -> Result<Value, String> {

	let stats = crate::IPC::AdvancedFeatures::Cache::mountain_get_cache_stats(
		app_handle,
	)
	.await?;

	M!(to_value(&stats) |> Context("Failed to serialize cache stats"))
}

use serde_json::{Value, to_value};

use tauri::AppHandle;
