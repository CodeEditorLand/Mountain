//! # Mountain::Binary::IPC::ProcessCommand::Memory
//!
//! ## What this is
//!
//! Tauri command `process_get_memory_info`: returns process memory in
//! `{private, shared, residentSet}` bytes from the shared
//! `Environment::Utility::ProcessMetrics` probe (`ps` on macOS, `tasklist` on
//! Windows, `/proc/self/statm` on Linux).
//!
//! ## What it refuses
//!
//! - Probe failures or unsupported platforms: zeroed triple.

use serde_json::{Value, json};

#[tauri::command]
pub async fn process_get_memory_info() -> Result<Value, String> {
	match crate::Environment::Utility::ProcessMetrics::Memory() {
		Some((Private, Shared, Resident)) => {
			Ok(json!({
				"private": Private,
				"residentSet": Resident,
				"shared": Shared
			}))
		},

		None => Ok(json!({ "private": 0, "residentSet": 0, "shared": 0 })),
	}
}
