//! # Mountain::Binary::IPC::HealthCommand::ExtensionHost
//!
//! ## What this is
//!
//! Tauri command `cocoon_extension_host_health`: extension-host (Cocoon)
//! health probe; wire name stays snake_case to match Wind's
//! `SharedProcessProxy` invoker. Ready when Vine's `cocoon-main` sidecar
//! connection is live.
//!
//! ## What it refuses
//!
//! - No fabricated readiness: a disconnected Cocoon answers `false`.

use ::Vine::Client;

#[tauri::command]
pub async fn cocoon_extension_host_health() -> Result<bool, String> {
	Ok(Client::IsClientConnected::Fn("cocoon-main"))
}
