//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager: permission manager for IPC operations

pub mod New;

pub mod WithDefaults;

pub mod SeedDefaults;

pub mod ValidatePermission;

pub mod RequiredPermissions;

pub mod GetRolePermissions;

pub mod LogSecurityEvent;

pub mod GetAuditLog;

pub mod InitializeDefaults;

/// Permission manager for IPC operations
pub struct SecurityPermissionManager {
	pub(in crate::IPC::TauriIPCServer) roles: Arc<BBTreeMap<String, Role>>,

	pub(in crate::IPC::TauriIPCServer) permissions:
		Arc<BBTreeMap<String, Permission>>,

	pub(in crate::IPC::TauriIPCServer) audit_log:
		Arc<RwLock<std::collections::VecDeque<SecurityEvent>>>,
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

use crate::{
	IPC::TauriIPCServer::Security::{
		Permission::SecurityPermission as Permission,
		PermissionManager::SecurityPermissionManager as PermissionManager,
		Role::SecurityRoleRow as Role,
		SecurityContext::SecuritySecurityContext as SecurityContext,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
	},
	dev_log,
};
