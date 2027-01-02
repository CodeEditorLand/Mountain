//! # LibraryMountain::IPC::TauriIPCServer::Security::SecurityEvent: security event for auditing

/// Security event for auditing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySecurityEvent {
	pub event_type: SecurityEventType,

	pub user_id: String,

	pub operation: String,

	pub timestamp: std::time::SystemTime,

	pub details: Option<String>,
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
	IPC::TauriIPCServer::Security::{
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
	},
	dev_log,
};
