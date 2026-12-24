
use std::{
	collections::HashSet,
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


use crate::dev_log;

use crate::IPC::TauriIPCServer::Security::SecurityContext::Struct as SecurityContext;

use crate::IPC::TauriIPCServer::Security::SecurityEvent::Struct as SecurityEvent;

use crate::IPC::TauriIPCServer::Security::Role::Struct as Role;

use crate::IPC::TauriIPCServer::Security::Permission::Struct as Permission;

use crate::IPC::TauriIPCServer::Security::PermissionManager::Struct as PermissionManager;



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
pub struct Struct {
	pub(in crate::IPC::TauriIPCServer) roles:Arc<BBTreeMap<String, Role>>,

	pub(in crate::IPC::TauriIPCServer) permissions:Arc<BBTreeMap<String, Permission>>,

	pub(in crate::IPC::TauriIPCServer) audit_log:Arc<RwLock<std::collections::VecDeque<SecurityEvent>>>,
}
