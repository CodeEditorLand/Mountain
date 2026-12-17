//! # Mountain::Binary::IPC::HealthCommand::ExtensionHost
//!
//! ## What this is
//!
//! Tauri command `cocoon_extension_host_health`: extension-host (Cocoon)
//! health probe; wire name stays snake_case to match Wind's
//! `SharedProcessProxy` invoker.
//!
//! ## What it refuses
//!
//! - Real Cocoon health: stub returns `false` unconditionally pending gRPC
//!   wire-up.

#[tauri::command]
pub async fn cocoon_extension_host_health() -> Result<bool, String> {
	Ok(false)
}
