//! # Mountain::Binary::IPC::ProcessCommand::Platform: report platform id
//!
//! ## What this is
//!
//! Tauri command `process_get_platform`: returns the Wind/Node-style platform
//! identifier (`darwin`/`win32`/`linux`, else the raw OS name), mirroring
//! `process.platform`.
//!
//! ## What it refuses
//!
//! - Nothing: cannot fail on supported platforms.

#[tauri::command]
pub async fn process_get_platform() -> Result<String, String> {
	Ok(match std::env::consts::OS {
		"macos" => "darwin",
		"windows" => "win32",
		"linux" => "linux",
		Other => Other,
	}
	.to_string())
}
