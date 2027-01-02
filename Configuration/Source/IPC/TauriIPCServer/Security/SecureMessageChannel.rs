//! # LibraryMountain::IPC::TauriIPCServer::Security::SecureMessageChannel: AES-256-GCM and HMAC-SHA256 channel for IPC messages

pub mod New;

pub mod EncryptMessage;

pub mod DecryptMessage;

pub mod RotateKeys;

/// AES-256-GCM and HMAC-SHA256 channel for IPC messages.
pub struct SecuritySecureMessageChannel {
	/// AES-256-GCM key used to seal and open messages.
	pub(in crate::IPC::TauriIPCServer) encryption_key: LessSafeKey,

	/// 32-byte HMAC-SHA256 key used to authenticate ciphertext.
	pub(in crate::IPC::TauriIPCServer) hmac_key: Vec<u8>,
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
		Security::{
			EncryptedMessage::SecurityEncryptedMessage as EncryptedMessage,
			SecureMessageChannel::SecuritySecureMessageChannel as SecureMessageChannel,
		},
		Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
	},
	dev_log,
};
