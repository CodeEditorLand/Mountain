//! # LibraryMountain::IPC::TauriIPCServer::Compression::UncompressedBytes: bytes before gzip in `MessageCompressor`, read by `CompressionRatio`

/// Bytes before gzip in `MessageCompressor`, read by `CompressionRatio`.
pub(in crate::IPC::TauriIPCServer) static Static: AtomicU64 = AtomicU64::new(0);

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
	IPC::TauriIPCServer::Compression::{
		CompressionRatio::Fn as CompressionRatio,
		MessageCompressor::CompressionMessageCompressor as MessageCompressor,
	},
	dev_log,
};
