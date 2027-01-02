//! # LibraryMountain::IPC::TauriIPCServer::Server::MountainIPCGetStatus: tauri command handler for Wind to check connection status

/// Tauri command handler for Wind to check connection status
///
/// **Command Registration:** Registered in Tauri's invoke_handler
/// Called by Wind using: `app.Handle.invoke('mountain_ipc_get_status')`
///
/// **Response Format:**
/// ```json
/// {
///   "connected": true
/// }
/// ```
///
/// # Errors
/// Returns a string error when the IPC server is absent from app state or its
/// connection-status lock is poisoned.
#[tauri::command]
pub async fn mountain_ipc_get_status(
	app_handle: tauri::AppHandle,
) -> Result<ConnectionStatus, String> {
	match app_handle.try_state::<TauriIPCServer>() {
		Some(ipc_server) => {
			Ok(ConnectionStatus {
				connected: M!(ipc_server.GetConnectionStatus()

				|> Context("Failed to get connection status"))?,
			})
		},

		None => Err("IPC Server not found in application state".to_string()),
	}
}

use std::{
	io::{Read, Write},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::Duration,
};

use base64::{Engine, engine::general_purpose};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use ring::{
	aead::{self, AES_256_GCM, LessSafeKey, UnboundKey},
	hmac,
	rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{
	sync::{Mutex as AsyncMutex, RwLock, Semaphore},
	time::timeout,
};

use crate::{
	IPC::TauriIPCServer::Server::{
		ConnectionStatus::ServerConnectionStatusRow as ConnectionStatus,
		TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
	},
	dev_log,
};
