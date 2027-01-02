//! # LibraryMountain::IPC::TauriIPCServer::Security::SecurityContext: security context for permission validation

/// Security context for permission validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySecurityContext {
	pub user_id: String,

	pub roles: Vec<String>,

	pub permissions: Vec<String>,

	pub ip_address: String,

	pub timestamp: std::time::SystemTime,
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
	IPC::TauriIPCServer::Security::SecurityContext::SecuritySecurityContext as SecurityContext,
	dev_log,
};
