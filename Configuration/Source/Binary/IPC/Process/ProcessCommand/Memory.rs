//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Memory: process memory probe
//!
//! ## Contract
//!
//! - `process_get_memory_info() -> Result<Value, String>`: returns process
//!   memory in `{private, shared, residentSet}` bytes from the shared
//!   `Environment::Utility::ProcessMetrics` probe.
//! - Refuses probe failures and unsupported platforms by returning a zeroed
//!   triple (mechanism: `match` on `Option`).
//! - `MUST` keep the snake_case wire name `process_get_memory_info`.
//!
//! ## Limits
//!
//! - Does not distinguish an unsupported platform from a probe failure.

/// Returns process memory usage as `{private, shared, residentSet}` bytes.
///
/// # Errors
///
/// Does not currently return `Err`; a failed probe yields zeros.
#[tauri::command]
pub async fn process_get_memory_info() -> Result<Value, String> {

	match crate::Environment::Utility::ProcessMetrics::Memory::Fn() {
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

use serde_json::{Value, json};
