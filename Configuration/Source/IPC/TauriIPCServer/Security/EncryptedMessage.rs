//! # LibraryMountain::IPC::TauriIPCServer::Security::EncryptedMessage: encrypted IPC message payload

/// Encrypted IPC message payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEncryptedMessage {
	/// 12-byte AES-GCM nonce.
	pub(in crate::IPC::TauriIPCServer) nonce: Vec<u8>,

	/// Sealed message bytes including the authentication tag.
	pub(in crate::IPC::TauriIPCServer) ciphertext: Vec<u8>,

	/// HMAC-SHA256 tag over `ciphertext`.
	pub(in crate::IPC::TauriIPCServer) hmac_tag: Vec<u8>,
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
	IPC::TauriIPCServer::Security::EncryptedMessage::SecurityEncryptedMessage as EncryptedMessage,
	dev_log,
};
