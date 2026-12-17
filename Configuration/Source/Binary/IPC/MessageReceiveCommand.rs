//! # Mountain::Binary::IPC::MessageReceiveCommand
//!
//! ## What this is
//!
//! Tauri command `MountainIPCReceiveMessage`: receives a JSON message from
//! Wind, parses it into the expected structure and delegates to
//! `TauriIPCServer::mountain_ipc_receive_message`, returning `null`.
//!
//! ## What it refuses
//!
//! - Unparseable or unprocessable messages: error strings.

use serde_json::Value;
use tauri::AppHandle;

/// Receive messages from Wind through IPC.
///
/// This command accepts JSON messages from the Wind frontend and delegates
/// them to the TauriIPCServer for processing. The message is first parsed
/// to ensure it has the correct structure.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
/// * `message` - JSON value containing the message from Wind
///
/// # Returns
///
/// Returns a JSON response on success, or an error string on failure.
///
/// # Errors
///
/// Returns an error if:
/// - JSON message cannot be parsed into the expected structure
/// - TauriIPCServer processing fails
#[tauri::command]
pub async fn MountainIPCReceiveMessage(
	app_handle:AppHandle,

	message:Value,
) -> Result<Value, String> {
	crate::IPC::TauriIPCServer::mountain_ipc_receive_message(
		app_handle,
		M!(serde_json::from_value(message) |> Text)?,
	)
	.await?;

	Ok(Value::Null)
}
