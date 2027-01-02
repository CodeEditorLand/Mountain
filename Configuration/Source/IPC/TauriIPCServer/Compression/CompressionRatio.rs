//! # LibraryMountain::IPC::TauriIPCServer::Compression::CompressionRatio: aggregate gzip ratio over every compressed batch: uncompressed bytes divided by compressed bytes; `1.0` when nothing has been compressed yet

/// Aggregate gzip ratio over every compressed batch: uncompressed bytes divided
/// by compressed bytes; `1.0` when nothing has been compressed yet.
pub fn Fn() -> f64 {
	let Compressed = COMPRESSED_BYTES.load(Ordering::Relaxed);

	match Compressed {
		0 => 1.0,

		_ => {
			UNCOMPRESSED_BYTES.load(Ordering::Relaxed) as f64
				/ Compressed as f64
		},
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
	IPC::TauriIPCServer::Compression::{
		CompressedBytes::Static as COMPRESSED_BYTES,
		UncompressedBytes::Static as UNCOMPRESSED_BYTES,
	},
	dev_log,
};
