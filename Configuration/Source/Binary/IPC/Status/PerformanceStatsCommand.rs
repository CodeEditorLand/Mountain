//! # LibraryMountain::Binary::IPC::Status::PerformanceStatsCommand: performance statistics command
//!
//! ## Contract
//!
//! - `MountainGetPerformanceStats(app_handle) -> Result<Value, String>`:
//!   returns application performance metrics from
//!   `AdvancedFeatures::Performance`.
//! - Refuses collection and serialisation failures with error strings
//!   (mechanism: `Result`, `M!` `Context`).
//!
//! ## Limits
//!
//! - Reports the provider's statistics without reshaping them…

/// Returns current performance statistics for monitoring.
///
/// # Errors
///
/// Returns an error if the statistics cannot be collected or serialised.
#[tauri::command]
pub async fn MountainGetPerformanceStats(
	app_handle:AppHandle,
) -> Result<Value, String> {

	let stats =
		crate::IPC::AdvancedFeatures::Performance::mountain_get_performance_stats(app_handle)
			.await?;

	M!(to_value(&stats) |> Context("Failed to serialize performance stats"))
}

use serde_json::{Value, to_value};

use tauri::AppHandle;
