//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer: queue of outbound messages waiting for the connection to Wind

pub mod Lifecycle;

pub mod Dispatch;

pub mod Security;

pub mod MaxQueuedMessages;

#[cfg(test)]
mod Test;

/// Queue of outbound messages waiting for the connection to Wind.
///
/// Every build uses the shared bounded `Reactor::Ring<TauriIPCMessage>` owner
/// with `MaxQueuedMessages::Const` slots: `push` appends at the back and
/// evicts the oldest queued message on overflow (counted in `dropped`),
/// `pop_front` drains oldest-first, and `push_front` restores a failed message
/// at the front.
pub(in crate::IPC::TauriIPCServer) type MessageQueue =
	Reactor::Ring::Ring<TauriIPCMessage>;

/// Mountain-side IPC server stored in Tauri app state.
#[derive(Clone)]
pub struct ServerTauriIPCServer {
	/// Tauri app handle used to emit events to Wind.
	pub(in crate::IPC::TauriIPCServer) app_handle: AppHandle,

	/// Channel name to registered listener callbacks.
	pub(in crate::IPC::TauriIPCServer) listeners:
		Arc<BBTreeMap<String, Vec<ListenerCallback>>>,

	/// Whether the server currently reports a connection to Wind. Atomic so
	/// the per-message status check in `SendMessage` does not take a lock.
	pub(in crate::IPC::TauriIPCServer) is_connected: Arc<AtomicBool>,

	/// Messages queued while the connection is down, in the bounded
	/// drop-oldest FIFO [`MessageQueue`] (`Reactor::Ring`).
	pub(in crate::IPC::TauriIPCServer) message_queue: Arc<Mutex<MessageQueue>>,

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
		crate::IPC::Cancellation::State::Registry::StateRegistryType,

	/// Number of entries in `inflight_registry`. The sync `bbtree::BBTreeMap`
	/// has no `len()`, and scanning the tree on every correlated request was
	/// O(in-flight).
	pub(crate) inflight_count: Arc<std::sync::atomic::AtomicUsize>,

	/// One permission table for the server's lifetime. Constructing and
	/// seeding a fresh `PermissionManager` on every envelope allocated ~30
	/// strings per message.
	pub(crate) permission_manager: Arc<PermissionManager>,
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
		Compression::MessageCompressor::CompressionMessageCompressor as MessageCompressor,
		Connection::{
			ConnectionPool::ConnectionConnectionPool as ConnectionPool,
			ConnectionStats::ConnectionConnectionStats as ConnectionStats,
		},
		Dispose,
		InitializeDefaults,
		ProcessMessageQueue,
		Security::{
			EncryptedMessage::SecurityEncryptedMessage as EncryptedMessage,
			PermissionManager::SecurityPermissionManager as PermissionManager,
			SecureMessageChannel::SecuritySecureMessageChannel as SecureMessageChannel,
			SecurityContext::SecuritySecurityContext as SecurityContext,
			SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		},
		SendMessage,
		Server::{
			ConnectionStatus::ServerConnectionStatusRow as ConnectionStatus,
			ListenerCallback::ServerListenerCallbackType as ListenerCallback,
			TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage,
			TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
		},
		StartHealthMonitoring,
		ValidatePermission,
	},
	dev_log,
};