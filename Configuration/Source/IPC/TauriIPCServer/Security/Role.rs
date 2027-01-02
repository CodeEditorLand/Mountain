//! # LibraryMountain::IPC::TauriIPCServer::Security::Role: role definition for RBAC

/// Role definition for RBAC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityRoleRow {
	pub name: String,

	pub permissions: Vec<String>,

	pub description: String,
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
	IPC::TauriIPCServer::Security::Role::SecurityRoleRow as Role,
	dev_log,
};
