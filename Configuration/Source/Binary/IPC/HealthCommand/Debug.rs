//! # Mountain::Binary::IPC::HealthCommand::Debug: DAP health stub
//!
//! ## What this is
//!
//! Tauri command `cocoon_debug_service_health`: debug-adapter-protocol
//! service health probe.
//!
//! ## What it refuses
//!
//! - Real DAP status: the stub always returns `false` pending wire-up.

#[tauri::command]
pub async fn cocoon_debug_service_health() -> Result<bool, String> { Ok(false) }
