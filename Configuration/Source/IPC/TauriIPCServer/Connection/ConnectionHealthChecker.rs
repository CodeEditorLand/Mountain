//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionHealthChecker: stateless health checker for connection handles

pub mod New;

pub mod CheckConnectionHealth;

/// Stateless health checker for connection handles.
pub(in crate::IPC::TauriIPCServer) struct ConnectionConnectionHealthChecker {}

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
	IPC::TauriIPCServer::Connection::{
		ConnectionHandle::ConnectionConnectionHandle as ConnectionHandle,
		ConnectionHealthChecker::ConnectionConnectionHealthChecker as ConnectionHealthChecker,
	},
	dev_log,
};
