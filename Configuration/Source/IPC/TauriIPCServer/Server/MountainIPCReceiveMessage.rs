//! # LibraryMountain::IPC::TauriIPCServer::Server::MountainIPCReceiveMessage: tauri command that receives one IPC message from Wind and dispatches it; cancel envelopes are handled before permission validation

/// Tauri command that receives one IPC message from Wind and dispatches it;
/// cancel envelopes are handled before permission validation.
///
/// # Errors
/// Returns a string error when the IPC server is absent or permission
/// validation fails.
#[tauri::command]
pub async fn mountain_ipc_receive_message(
	app_handle: tauri::AppHandle,

	Message: TauriIPCMessage,
) -> Result<(), String> {
	ReceiveMessage::Fn(app_handle, Message).await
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
	IPC::TauriIPCServer::{
		ReceiveMessage,
		Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
	},
	dev_log,
};
