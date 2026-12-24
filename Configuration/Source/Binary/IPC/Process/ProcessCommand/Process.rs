//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Process: report PID
//!
//! ## Contract
//!
//! - `process_get_pid() -> Result<u32, String>`: returns the running process ID
//!   via `std::process::id()`.
//! - `MUST` keep the snake_case wire name `process_get_pid`.
//!
//! ## Limits
//!
//! - Does not verify that the PID remains alive after the call.
//! - Does not return `Err`.

/// Returns the current process ID.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn process_get_pid() -> Result<u32, String> { Ok(std::process::id()) }
