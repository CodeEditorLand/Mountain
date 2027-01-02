//! # LibraryMountain::IPC::TauriIPCServer::Server::ConnectionStatus: connection status payload emitted on `vscode-ipc-status` and returned by `mountain_ipc_get_status`

/// Connection status payload emitted on `vscode-ipc-status` and returned by
/// `mountain_ipc_get_status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConnectionStatusRow {
	/// Whether the IPC server currently reports a connection.
	pub connected: bool,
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
	IPC::TauriIPCServer::Server::ConnectionStatus::ServerConnectionStatusRow as ConnectionStatus,
	dev_log,
};
