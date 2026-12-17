//! # Mountain::Binary::IPC::HealthCommand::Search: search health probe
//!
//! ## What this is
//!
//! Tauri command `cocoon_search_service_health`: reports whether the search
//! service is ready, using file system reachability as its readiness signal.
//!
//! ## What it refuses
//!
//! - Nothing locally: the probe currently always returns `true`.

#[tauri::command]
pub async fn cocoon_search_service_health() -> Result<bool, String> { Ok(true) }
