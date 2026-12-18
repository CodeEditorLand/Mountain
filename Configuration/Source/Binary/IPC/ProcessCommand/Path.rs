//! # Mountain::Binary::IPC::ProcessCommand::Path: report executable path
//!
//! ## What this is
//!
//! Tauri command `process_get_exec_path`: returns the absolute path of the
//! running Mountain executable; wire identifier stays snake_case to match
//! Wind's `ProcessPolyfill` invoker.
//!
//! ## What it refuses
//!
//! - An unresolvable executable path: returned as an error string.

#[tauri::command]
pub async fn process_get_exec_path() -> Result<String, String> {
	M!(std::env::current_exe()
		.map(|P| M!(P |> Lossy))
		|> Context("Failed to get exec path"))
}
