pub mod Lifecycle;

pub mod Dispatch;

pub mod Security;

#[cfg(feature = "ReactorIPC")]
pub mod MaxQueuedMessages;

#[cfg(test)]
mod Test;

/// Queue of outbound messages waiting for the connection to Wind.
///
/// Without `ReactorIPC` this is the original unbounded
/// `Vec<TauriIPCMessage>`: `push` appends and `pop` removes the newest
/// message (stack order), while `insert(0, ..)` puts a failed message back.
///
/// With `ReactorIPC` this is `Reactor::Ring<TauriIPCMessage>`: a bounded FIFO
/// ring of `MaxQueuedMessages::Const` slots that drops the oldest queued
/// message on overflow, drains oldest-first with `pop_front`, and restores a
/// failed message at the front with `push_front`.
#[cfg(feature = "ReactorIPC")]
pub(in crate::IPC::TauriIPCServer) type MessageQueue =
	Reactor::Ring<TauriIPCMessage>;

/// Original unbounded stack-ordered outbound queue (default mode).
#[cfg(not(feature = "ReactorIPC"))]
pub(in crate::IPC::TauriIPCServer) type MessageQueue = Vec<TauriIPCMessage>;

/// Mountain-side IPC server stored in Tauri app state.
#[derive(Clone)]
pub struct Struct {

	/// Tauri app handle used to emit events to Wind.
	pub(in crate::IPC::TauriIPCServer) app_handle:AppHandle,

	/// Channel name to registered listener callbacks.
	pub(in crate::IPC::TauriIPCServer) listeners:
		Arc<BBTreeMap<String, Vec<ListenerCallback>>>,

	/// Whether the server currently reports a connection to Wind. Atomic so
	/// the per-message status check in `SendMessage` does not take a lock.
	pub(in crate::IPC::TauriIPCServer) is_connected:Arc<AtomicBool>,

	/// Messages queued while the connection is down, in the cfg-selected
	/// [`MessageQueue`]: an unbounded `Vec` by default, or a bounded
	/// drop-oldest `Reactor::Ring` under `ReactorIPC`.
	pub(in crate::IPC::TauriIPCServer) message_queue:Arc<Mutex<MessageQueue>>,

	/// Per-server cancel tombstones, keyed by (channel, correlation id), so a
	/// caller-supplied id collision in one channel cannot suppress a
	/// completion in another. Arc-backed so clones of the managed server share
	/// one registry.
	pub(crate) cancel_registry:
		Arc<Mutex<bbtree::unsync::BBTreeSet<(String, String)>>>,

	/// Per-server settled tombstones, keyed by (channel, correlation id);
	/// Arc-backed like `cancel_registry`.
	pub(crate) settled_registry:
		Arc<Mutex<bbtree::unsync::BBTreeSet<(String, String)>>>,

	/// Correlation id to admitted request, shared with `IPC::Cancellation`:
	/// `mountain_ipc_invoke` inserts at admission and removes on return,
	/// `Cancellation::Consume` removes when a cancel arrives. Arc-backed so
	/// clones of the managed server share one table.
	pub(crate) inflight_registry:
		crate::IPC::Cancellation::State::Registry::Type,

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
	IPC::TauriIPCServer::{
		Compression::MessageCompressor::Struct as MessageCompressor,
		Connection::{
			ConnectionPool::Struct as ConnectionPool,
			ConnectionStats::Struct as ConnectionStats,
		},
		Dispose,
		InitializeDefaults,
		ProcessMessageQueue,
		Security::{
			EncryptedMessage::Struct as EncryptedMessage,
			PermissionManager::Struct as PermissionManager,
			SecureMessageChannel::Struct as SecureMessageChannel,
			SecurityContext::Struct as SecurityContext,
			SecurityEvent::Struct as SecurityEvent,
		},
		SendMessage,
		Server::{
			ConnectionStatus::Struct as ConnectionStatus,
			ListenerCallback::Type as ListenerCallback,
			TauriIPCMessage::Struct as TauriIPCMessage,
			TauriIPCServer::Struct as TauriIPCServer,
		},
		StartHealthMonitoring,
		ValidatePermission,
	},
	dev_log,
};
