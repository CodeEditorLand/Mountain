//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionStats: snapshot of connection pool counters

/// Snapshot of connection pool counters.
#[derive(Debug, Clone, Default)]
pub struct ConnectionConnectionStats {
	/// Number of handles currently in the active map.
	pub total_connections: usize,

	/// Number of active handles reporting healthy.
	pub healthy_connections: usize,

	/// Configured pool capacity.
	pub max_connections: usize,

	/// Semaphore permits currently available.
	pub available_permits: usize,

	/// Configured acquire timeout.
	pub connection_timeout: Duration,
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
	IPC::TauriIPCServer::Connection::ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	dev_log,
};
