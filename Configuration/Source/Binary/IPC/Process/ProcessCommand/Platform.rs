//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Platform: report platform id
//!
//! ## Contract
//!
//! - `process_get_platform() -> Result<String, String>`: returns the
//!   Wind/Node-style platform identifier (`darwin`/`win32`/`linux`, else the
//!   raw OS name), mirroring `process.platform`.
//! - `MUST` keep the snake_case wire name `process_get_platform`.
//!
//! ## Limits
//!
//! - Reports the compile-time target OS, not runtime detection.
//! - Does not return `Err`.

/// Returns the Wind/Node-style platform identifier for the target OS.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn process_get_platform() -> Result<String, String> {

	Ok(match Hosted::Platform::OS::Const {
		"macos" => "darwin",
		"windows" => "win32",
		"linux" => "linux",
		Other => Other,
	}
	.to_string())
}
