//! # Mountain::IPC::AdvancedFeatures::Cache
//!
//! ## What this is
//!
//! Tauri command `mountain_get_cache_stats`: returns the `MessageCache::Struct`
//! snapshot (entries + hit/miss counters) from the `Features` app state.
//!
//! ## What it refuses
//!
//! - Missing `Features` state: returns the error `"AdvancedFeatures not found
//!   in application state"`.

use tauri::Manager;

use crate::{
	IPC::AdvancedFeatures::{
		Features::Struct as Features,
		MessageCache::Struct as MessageCache,
	},
	dev_log,
};

#[tauri::command]
pub async fn mountain_get_cache_stats(
	app_handle:tauri::AppHandle,
) -> Result<MessageCache, String> {
	dev_log!("lifecycle", "Tauri command: get_cache_stats");

	match app_handle.try_state::<Features>() {
		Some(features) => features.get_cache_stats().await,

		None => {
			Err("AdvancedFeatures not found in application state".to_string())
		},
	}
}
