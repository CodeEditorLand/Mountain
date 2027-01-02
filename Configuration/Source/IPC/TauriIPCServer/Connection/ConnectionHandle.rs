//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHandle: one tracked IPC connection handle

pub mod New;

pub mod UpdateHealth;

pub mod IsHealthy;

pub mod IsAlive;

/// One tracked IPC connection handle.
#[derive(Clone)]
pub struct ConnectionConnectionHandle {
	/// Unique handle id (UUID v4).
	pub id: String,

	/// Wall-clock epoch milliseconds when the handle was created.
	pub created_at: u64,

	/// Wall-clock epoch milliseconds of the last health update.
	pub last_used: u64,

	/// Health score from 0.0 to 100.0.
	pub health_score: f64,

	/// Consecutive failures since the last success.
	pub error_count: usize,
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
	IPC::TauriIPCServer::Connection::ConnectionHandle::ConnectionConnectionHandle as ConnectionHandle,
	dev_log,
};
