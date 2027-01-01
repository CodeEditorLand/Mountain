//! # LibraryMountain::Binary::IPC::Process::ProcessCommand::Environment: shell environment
//!
//! ## Contract
//!
//! - `process_get_shell_env() -> Result<BBTreeMap<String, String>, String>`:
//!   returns the full environment of the Mountain process (inherited from the
//!   user's shell), i.e. `process.env` for renderer code.
//! - `MUST` keep the snake_case wire name `process_get_shell_env`.
//!
//! ## Limits
//!
//! - Snapshots the process environment at call time and does not filter
//!   secrets.
//! - Does not return `Err`.

/// Returns the Mountain process environment as a key-value map.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn process_get_shell_env() -> Result<BBTreeMap<String, String>, String>
{

	Ok(Hosted::Environment::Read::Vars().into_iter().collect())
}

use bbtree::unsync::BBTreeMap;
