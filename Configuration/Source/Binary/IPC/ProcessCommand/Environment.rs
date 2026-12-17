//! # Mountain::Binary::IPC::ProcessCommand::Environment: shell environment
//!
//! ## What this is
//!
//! Tauri command `process_get_shell_env`: returns the full environment of the
//! Mountain process (inherited from the user's shell), i.e. `process.env` for
//! renderer code.
//!
//! ## What it refuses
//!
//! - Nothing locally: cannot fail on supported platforms.

use std::collections::HashMap;

#[tauri::command]
pub async fn process_get_shell_env() -> Result<HashMap<String, String>, String>
{
	Ok(std::env::vars().collect())
}
