//! # LibraryMountain::IPC::TauriIPCServer::Connection::ConnectionPool: connection pool for IPC operations: tracks active handles and samples their health

pub mod New;

pub mod GetConnection;

pub mod ReleaseConnection;

pub mod GetStats;

pub mod CleanUpStaleConnections;

pub mod StartHealthMonitoring;

/// Connection pool for IPC operations: tracks active handles and samples their
/// health.
pub struct ConnectionConnectionPool {
	/// Semaphore capacity and the `max_connections` reported by `GetStats`.
	pub(in crate::IPC::TauriIPCServer) MaxConnections: usize,

	/// Timeout for acquiring a semaphore permit in `GetConnection`.
	pub(in crate::IPC::TauriIPCServer) ConnectionTimeout: Duration,

	/// Permit source; `GetConnection` acquires one per call.
	pub(in crate::IPC::TauriIPCServer) Semaphore: Arc<Semaphore>,

	/// Live connection handles keyed by handle id.
	pub(in crate::IPC::TauriIPCServer) ActiveConnection:
		Arc<BBTreeMap<String, ConnectionHandle>>,

	/// Health checker shared with the monitoring tasks.
	pub(in crate::IPC::TauriIPCServer) HealthChecker:
		Arc<AsyncMutex<ConnectionHealthChecker>>,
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
	IPC::TauriIPCServer::Connection::{
		ConnectionHandle::ConnectionConnectionHandle as ConnectionHandle,
		ConnectionHealthChecker::ConnectionConnectionHealthChecker as ConnectionHealthChecker,
		ConnectionPool::ConnectionConnectionPool as ConnectionPool,
		ConnectionStats::ConnectionConnectionStats as ConnectionStats,
	},
	dev_log,
};
