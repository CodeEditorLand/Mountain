//! # Mountain::Binary::IPC::HealthCommand::Process: shared-process probe
//!
//! ## What this is
//!
//! Tauri command `shared_process_service_health`: generic shared-process
//! service health probe with a hard-coded readiness map for the three shipped
//! services (`storage`/`update`/`search`).
//!
//! ## What it refuses
//!
//! - Unknown services: return `false`.

#[tauri::command]
pub async fn shared_process_service_health(
	service:String,
) -> Result<bool, String> {
	match service.as_str() {
		"storage" | "update" | "search" => Ok(true),

		_ => Ok(false),
	}
}
