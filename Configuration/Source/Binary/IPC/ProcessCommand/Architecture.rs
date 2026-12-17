//! # Mountain::Binary::IPC::ProcessCommand::Architecture: report CPU arch
//!
//! ## What this is
//!
//! Tauri command `process_get_arch`: returns the CPU architecture string
//! (`x86_64`, `aarch64`, ...) from `std::env::consts::ARCH`.
//!
//! ## What it refuses
//!
//! - Nothing: cannot fail on supported platforms.

#[tauri::command]
pub async fn process_get_arch() -> Result<String, String> {
	Ok(std::env::consts::ARCH.to_string())
}
