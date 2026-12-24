
pub mod Lifecycle;

pub mod Dispatch;

pub mod Security;


/// Mountain-side IPC server stored in Tauri app state.
#[derive(Clone)]
pub struct Struct {
	/// Tauri app handle used to emit events to Wind.
	pub(in crate::IPC::TauriIPCServer) app_handle:AppHandle,

	/// Channel name to registered listener callbacks.
	pub(in crate::IPC::TauriIPCServer) listeners:Arc<BBTreeMap<String, Vec<ListenerCallback>>>,

	/// Whether the server currently reports a connection to Wind. Atomic so
	/// the per-message status check in `SendMessage` does not take a lock.
	pub(in crate::IPC::TauriIPCServer) is_connected:Arc<AtomicBool>,

	/// Messages queued while the connection is down.
	pub(in crate::IPC::TauriIPCServer) message_queue:Arc<Mutex<Vec<TauriIPCMessage>>>,

	/// Per-server cancel tombstones, keyed by (channel, correlation id), so a
	/// caller-supplied id collision in one channel cannot suppress a
	/// completion in another. Arc-backed so clones of the managed server share
	/// one registry.
	pub(crate) cancel_registry:Arc<Mutex<HashSet<(String, String)>>>,

	/// Per-server settled tombstones, keyed by (channel, correlation id);
	/// Arc-backed like `cancel_registry`.
	pub(crate) settled_registry:Arc<Mutex<HashSet<(String, String)>>>,

	/// Correlation id to admitted request, shared with `IPC::Cancellation`:
	/// `mountain_ipc_invoke` inserts at admission and removes on return,
	/// `Cancellation::Consume` removes when a cancel arrives. Arc-backed so
	/// clones of the managed server share one table.
	pub(crate) inflight_registry:crate::IPC::Cancellation::State::Registry::Type,

	/// Number of entries in `inflight_registry`. The sync `bbtree::BBTreeMap`
	/// has no `len()`, and scanning the tree on every correlated request was
	/// O(in-flight).
	pub(crate) inflight_count:Arc<std::sync::atomic::AtomicUsize>,

	/// One permission table for the server's lifetime. Constructing and
	/// seeding a fresh `PermissionManager` on every envelope allocated ~30
	/// strings per message.
	pub(crate) permission_manager:Arc<PermissionManager>,
}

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

use crate::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct as TauriIPCMessage;

use crate::IPC::TauriIPCServer::Server::ConnectionStatus::Struct as ConnectionStatus;

use crate::IPC::TauriIPCServer::Server::ListenerCallback::Type as ListenerCallback;

use crate::IPC::TauriIPCServer::Compression::MessageCompressor::Struct as MessageCompressor;

use crate::IPC::TauriIPCServer::Connection::ConnectionPool::Struct as ConnectionPool;

use crate::IPC::TauriIPCServer::Connection::ConnectionStats::Struct as ConnectionStats;

use crate::IPC::TauriIPCServer::Security::SecureMessageChannel::Struct as SecureMessageChannel;

use crate::IPC::TauriIPCServer::Security::EncryptedMessage::Struct as EncryptedMessage;

use crate::IPC::TauriIPCServer::Security::SecurityContext::Struct as SecurityContext;

use crate::IPC::TauriIPCServer::Security::PermissionManager::Struct as PermissionManager;

use crate::IPC::TauriIPCServer::Security::SecurityEvent::Struct as SecurityEvent;

use crate::IPC::TauriIPCServer::Server::TauriIPCServer::Struct as TauriIPCServer;


use crate::IPC::TauriIPCServer::{Dispose, InitializeDefaults, ProcessMessageQueue, SendMessage, StartHealthMonitoring, ValidatePermission};
