//! # LibraryMountain::IPC::AdvancedFeatures::Cache: cache statistics command
//!
//! ## Contract
//!
//! - `mountain_get_cache_stats(<AppHandle>) -> Result<MessageCache, String>`:
//!   returns a clone of the `MessageCache` snapshot (entries plus hit/miss
//!   counters) from the `Features` app state.
//! - Refuses a missing `Features` state with the error `"AdvancedFeatures not
//!   found in application state"` (mechanism: `match` on `try_state`).
//!
//! ## Limits
//!
//! - The returned snapshot is a clone; later cache mutations are not reflected.
//!
//! External contract: the `#[tauri::command]` function name is the wire method
//! name.

/// Return the current message cache snapshot from the managed `Features` state.
#[tauri::command]
pub async fn mountain_get_cache_stats(
	app_handle: tauri::AppHandle,
) -> Result<MessageCache, String> {
	dev_log!("lifecycle", "Tauri command: get_cache_stats");

	match app_handle.try_state::<Features>() {
		Some(features) => features.GetCacheStats().await,

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		Features::AdvancedFeaturesFeatures as Features,
		MessageCache::AdvancedFeaturesMessageCache as MessageCache,
	},
	dev_log,
};
