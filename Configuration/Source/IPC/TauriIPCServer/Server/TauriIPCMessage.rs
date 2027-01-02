//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCMessage: IPC message matching Wind's `ITauriIPCMessage` interface

/// IPC message matching Wind's `ITauriIPCMessage` interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerTauriIPCMessage {
	/// Logical channel the message belongs to.
	pub channel: String,

	/// JSON payload carried on the channel.
	pub data: serde_json::Value,

	/// Optional sender identifier (`"mountain"` for server-sent messages).
	pub sender: Option<String>,

	/// Unix epoch timestamp in milliseconds.
	pub timestamp: u64,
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
	IPC::TauriIPCServer::Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
	dev_log,
};
