//! # Mountain::Binary::IPC::ProcessCommand::Process: report PID
//!
//! ## What this is
//!
//! Tauri command `process_get_pid`: returns the running process ID via
//! `std::process::id()`.
//!
//! ## What it refuses
//!
//! - Nothing: cannot fail on supported platforms.

#[tauri::command]
pub async fn process_get_pid() -> Result<u32, String> { Ok(std::process::id()) }
