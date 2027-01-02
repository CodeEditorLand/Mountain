//! # LibraryMountain::IPC::TauriIPCServer::Compression::MessageCompressor: gzip compressor for batches of IPC messages

pub mod New;

pub mod CompressMessages;

pub mod DecompressMessages;

pub mod ShouldBatch;

/// Gzip compressor for batches of IPC messages.
pub struct CompressionMessageCompressor {
	/// Gzip compression level passed to `Compression::new`.
	CompressionLevel: u32,

	/// Message count at or above which `ShouldBatch` reports true.
	BatchSize: usize,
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
		Compression::{
			CompressedBytes::Static as COMPRESSED_BYTES,
			CompressionRatio::Fn as CompressionRatio,
			MessageCompressor::CompressionMessageCompressor as MessageCompressor,
			UncompressedBytes::Static as UNCOMPRESSED_BYTES,
		},
		Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
	},
	dev_log,
};
