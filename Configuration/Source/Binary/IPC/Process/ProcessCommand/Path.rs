//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Path: report executable path
//!
//! ## Contract
//!
//! - `process_get_exec_path() -> Result<String, String>`: returns the absolute
//!   path of the running Mountain executable.
//! - Refuses an unresolvable executable path with an error string (mechanism:
//!   `Result`, `M!` `Context`).
//! - `MUST` keep the snake_case wire name `process_get_exec_path` to match
//!   Wind's `ProcessPolyfill` invoker.
//!
//! ## Limits
//!
//! - Converts the path lossily, replacing invalid UTF-8 sequences.

/// Returns the running executable's path as a string.
///
/// # Errors
///
/// Returns an error if `std::env::current_exe` fails.
#[tauri::command]
pub async fn process_get_exec_path() -> Result<String, String> {

	M!(std::env::current_exe()
		.map(|P| M!(P |> Lossy))
		|> Context("Failed to get exec path"))
}
