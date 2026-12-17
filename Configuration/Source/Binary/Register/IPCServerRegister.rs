//! # Mountain::Binary::Register::IPCServerRegister
//!
//! ## What this is
//!
//! Creates and initialises the Tauri IPC server, storing it in Tauri state via
//! `manage`; the server provides message routing between Wind and native code,
//! status reporting, command invocation and configuration synchronisation.
//!
//! ## What it refuses
//!
//! - Nothing locally: always returns the managed server (`Result` kept for
//!   callers).

use tauri::Manager;

use crate::{IPC::TauriIPCServer::TauriIPCServer, dev_log};

/// Creates and initializes the Tauri IPC server, storing it in Tauri state.
///
/// # Arguments
///
/// * `ApplicationHandle` - The Tauri application handle
///
/// # Returns
///
/// A `Result` indicating success or failure.
///
/// # IPC Server Functionality
///
/// The Tauri IPC server provides:
/// - Message routing between Wind and native code
/// - Status reporting for IPC operations
/// - Command invocation for frontend communication
/// - Configuration synchronization
///
/// # Errors
///
/// Returns an error if IPC server initialization or state management fails.
pub fn IPCServerRegister(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<TauriIPCServer, String> {
	let ipc_server = TauriIPCServer::new(ApplicationHandle.clone());

	ApplicationHandle.manage(ipc_server.clone());

	dev_log!("lifecycle", "[IPC] [Server] IPC server initialized and managed.");

	Ok(ipc_server)
}
