//! # LibraryMountain::Binary::Register::IPCServerRegister: IPC server registration
//!
//! ## Contract
//!
//! - `IPCServerRegister(<ApplicationHandle>) -> Result<TauriIPCServer,
//!   String>`: creates the Tauri IPC server, stores a clone in Tauri state via
//!   `manage` and returns it.
//! - `MUST` store the server in Tauri state before returning.
//! - Never returns `Err`: the `Result` return type is kept for callers
//!   (mechanism: the body has no `Err` path).
//!
//! ## Limits
//!
//! - The `manage` result is ignored; replacing an existing managed value is not
//!   reported.
//! - Routing, status and sync behaviour belongs to `IPC::TauriIPCServer`.

/// Creates and initialises the Tauri IPC server and stores it in Tauri state.
///
/// Always returns `Ok(<Server>)`; the `manage` result is not inspected.
pub fn IPCServerRegister(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<TauriIPCServer, String> {

	let ipc_server = TauriIPCServer::new(ApplicationHandle.clone());

	ApplicationHandle.manage(ipc_server.clone());

	dev_log!("lifecycle", "[IPC] [Server] IPC server initialized and managed.");

	Ok(ipc_server)
}

use tauri::Manager;

use crate::{
	IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
	dev_log,
};
