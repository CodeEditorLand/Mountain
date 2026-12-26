//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Architecture: report CPU arch
//!
//! ## Contract
//!
//! - `process_get_arch() -> Result<String, String>`: returns the CPU
//!   architecture string (`x86_64`, `aarch64`, ...) from
//!   `std::env::consts::ARCH`.
//! - `MUST` keep the snake_case wire name `process_get_arch`.
//!
//! ## Limits
//!
//! - Reports the compile-time target architecture, not a runtime probe.
//! - Does not return `Err`.

/// Returns the compile-time CPU architecture identifier.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn process_get_arch() -> Result<String, String> {

	Ok(std::env::consts::ARCH.to_string())
}
