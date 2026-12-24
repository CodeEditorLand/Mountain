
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

use crate::IPC::TauriIPCServer::Compression::CompressedBytes::Static as COMPRESSED_BYTES;

use crate::IPC::TauriIPCServer::Compression::UncompressedBytes::Static as UNCOMPRESSED_BYTES;

use crate::IPC::TauriIPCServer::Compression::CompressionRatio::Fn as CompressionRatio;

use crate::IPC::TauriIPCServer::Compression::MessageCompressor::Struct as MessageCompressor;


pub mod New;

pub mod CompressMessages;

pub mod DecompressMessages;

pub mod ShouldBatch;


/// Gzip compressor for batches of IPC messages.
pub struct Struct {
	/// Gzip compression level passed to `Compression::new`.
	CompressionLevel:u32,

	/// Message count at or above which `ShouldBatch` reports true.
	BatchSize:usize,
}
