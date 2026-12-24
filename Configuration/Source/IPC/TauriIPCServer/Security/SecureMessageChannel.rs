


pub mod New;

pub mod EncryptMessage;

pub mod DecryptMessage;

pub mod RotateKeys;


/// AES-256-GCM and HMAC-SHA256 channel for IPC messages.
pub struct Struct {
	/// AES-256-GCM key used to seal and open messages.
	pub(in crate::IPC::TauriIPCServer) encryption_key:LessSafeKey,

	/// 32-byte HMAC-SHA256 key used to authenticate ciphertext.
	pub(in crate::IPC::TauriIPCServer) hmac_key:Vec<u8>,
}

use std::{
	collections::HashSet,
	io::{Read, Write},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::Duration,
};


use base64::{Engine, engine::general_purpose};

use bbtree::BBTreeMap;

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


use crate::dev_log;

use crate::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct as TauriIPCMessage;

use crate::IPC::TauriIPCServer::Security::EncryptedMessage::Struct as EncryptedMessage;

use crate::IPC::TauriIPCServer::Security::SecureMessageChannel::Struct as SecureMessageChannel;
