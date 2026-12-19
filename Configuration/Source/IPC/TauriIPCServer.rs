//! # Mountain::IPC::TauriIPCServer: Mountain<->Wind IPC bridge
//!
//! ## Contract
//!
//! - Declares the bridge types (`TauriIPCMessage`, `ConnectionStatus`,
//!   `TauriIPCServer`, `MessageCompressor`, `ConnectionPool`,
//!   `ConnectionHandle`, `ConnectionStats`, `SecureMessageChannel`,
//!   `EncryptedMessage`, `SecurityContext`, `PermissionManager`,
//!   `SecurityEvent`, `SecurityEventType`, `Role`, `Permission`), the
//!   `CompressionRatio() -> f64` aggregate and the child modules
//!   `DecryptMessage`, `Dispose`, `InitializeDefaults`, `ProcessMessageQueue`,
//!   `ReceiveMessage`, `SendMessage`, `StartHealthMonitoring` and
//!   `ValidatePermission`.
//! - `CompressionRatio() -> f64`: uncompressed bytes divided by compressed
//!   bytes over every gzip batch; `1.0` while nothing has been compressed
//!   (mechanism: `match` on the compressed counter).
//! - `MUST` keep the `mountain_ipc_receive_message` and
//!   `mountain_ipc_get_status` command names because Sky invokes them by that
//!   wire name.
//! - `MUST` emit `vscode-ipc-status` and `vscode-ipc-Message` for Wind
//!   (mechanism: `AppHandle::emit` in `SendConnectionStatus`/`EmitMessage`).
//! - Refuses a missing `TauriIPCServer` in app state with `Err("IPC Server not
//!   found in application state")` (mechanism: `match` on `try_state`).
//!
//! ## Limits
//!
//! - `GetConnectionStats` and `SendWithPool` construct a fresh `ConnectionPool`
//!   per call, so pool state is not shared across calls.
//! - `ConnectionPool::GetConnection` drops its semaphore permit when it
//!   returns, so the pool does not bound concurrent connections.
//! - `RecordPerformanceMetrics` only logs; no metrics are stored.
//! - `IncomingMessage` logs listener errors and always returns `Ok(())`.
//! - `SecureMessageChannel` keys are generated per instance and are not
//!   persisted.

use std::{
	collections::HashSet,
	io::{Read, Write},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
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

pub mod DecryptMessage;

pub mod Dispose;

pub mod InitializeDefaults;

pub mod ProcessMessageQueue;

pub mod ReceiveMessage;

pub mod SendMessage;

pub mod StartHealthMonitoring;

pub mod ValidatePermission;

/// IPC message matching Wind's `ITauriIPCMessage` interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TauriIPCMessage {
	/// Logical channel the message belongs to.
	pub channel:String,

	/// JSON payload carried on the channel.
	pub data:serde_json::Value,

	/// Optional sender identifier (`"mountain"` for server-sent messages).
	pub sender:Option<String>,

	/// Unix epoch timestamp in milliseconds.
	pub timestamp:u64,
}

/// Connection status payload emitted on `vscode-ipc-status` and returned by
/// `mountain_ipc_get_status`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
	/// Whether the IPC server currently reports a connection.
	pub connected:bool,
}

/// Callback invoked with a message payload for one channel.
type ListenerCallback =
	Box<dyn Fn(serde_json::Value) -> Result<(), String> + Send + Sync>;

/// Mountain-side IPC server stored in Tauri app state.
#[derive(Clone)]
pub struct TauriIPCServer {
	/// Tauri app handle used to emit events to Wind.
	app_handle:AppHandle,

	/// Channel name to registered listener callbacks.
	listeners:Arc<BBTreeMap<String, Vec<ListenerCallback>>>,

	/// Whether the server currently reports a connection to Wind.
	is_connected:Arc<Mutex<bool>>,

	/// Messages queued while the connection is down.
	message_queue:Arc<Mutex<Vec<TauriIPCMessage>>>,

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
	pub(crate) inflight_registry:crate::IPC::Cancellation::Registry,

	/// Number of entries in `inflight_registry`. The sync `bbtree::BBTreeMap`
	/// has no `len()`, and scanning the tree on every correlated request was
	/// O(in-flight).
	pub(crate) inflight_count:Arc<std::sync::atomic::AtomicUsize>,

	/// One permission table for the server's lifetime. Constructing and
	/// seeding a fresh `PermissionManager` on every envelope allocated ~30
	/// strings per message.
	pub(crate) permission_manager:Arc<PermissionManager>,
}

/// Bytes after gzip in `MessageCompressor`, read by `CompressionRatio`.
static COMPRESSED_BYTES:AtomicU64 = AtomicU64::new(0);

/// Bytes before gzip in `MessageCompressor`, read by `CompressionRatio`.
static UNCOMPRESSED_BYTES:AtomicU64 = AtomicU64::new(0);

/// Aggregate gzip ratio over every compressed batch: uncompressed bytes divided
/// by compressed bytes; `1.0` when nothing has been compressed yet.
pub fn CompressionRatio() -> f64 {
	let Compressed = COMPRESSED_BYTES.load(Ordering::Relaxed);

	let Uncompressed = UNCOMPRESSED_BYTES.load(Ordering::Relaxed);

	match Compressed {
		0 => 1.0,

		_ => Uncompressed as f64 / Compressed as f64,
	}
}

/// Gzip compressor for batches of IPC messages.
pub struct MessageCompressor {
	/// Gzip compression level passed to `Compression::new`.
	CompressionLevel:u32,

	/// Message count at or above which `ShouldBatch` reports true.
	BatchSize:usize,
}

impl MessageCompressor {
	/// Creates a compressor with the given gzip level and batch size.
	pub fn new(CompressionLevel:u32, BatchSize:usize) -> Self {
		Self { BatchSize, CompressionLevel }
	}

	/// Serialises `Messages` as JSON and gzips the result, adding both byte
	/// counts to the `CompressionRatio` counters.
	///
	/// # Errors
	/// Returns a string error when serialization or gzip encoding fails.
	pub fn CompressMessages(
		&self,

		Messages:Vec<TauriIPCMessage>,
	) -> Result<Vec<u8>, String> {
		let SerializedMessages = M!(serde_json::to_vec(&Messages)
			|> Context("Failed to serialize messages"))?;

		let mut encoder =
			GzEncoder::new(Vec::new(), Compression::new(self.CompressionLevel));

		M!(encoder
			.write_all(&SerializedMessages)
			|> Context("Failed to compress messages"))?;

		let Compressed =
			M!(encoder.finish() |> Context("Failed to finish compression"))?;

		UNCOMPRESSED_BYTES
			.fetch_add(SerializedMessages.len() as u64, Ordering::Relaxed);

		COMPRESSED_BYTES.fetch_add(Compressed.len() as u64, Ordering::Relaxed);

		Ok(Compressed)
	}

	/// Decompresses gzip data back into IPC messages.
	///
	/// # Errors
	/// Returns a string error when gunzip decoding or JSON deserialization
	/// fails.
	pub fn DecompressMessages(
		&self,

		CompressedData:&[u8],
	) -> Result<Vec<TauriIPCMessage>, String> {
		let mut decoder = GzDecoder::new(CompressedData);

		let mut DecompressedData = Vec::new();

		M!(decoder
			.read_to_end(&mut DecompressedData)
			|> Context("Failed to decompress data"))?;

		M!(serde_json::from_slice(&DecompressedData)
			|> Context("Failed to deserialize messages"))
	}

	/// True when `MessagesCount` is at least the configured batch size.
	pub fn ShouldBatch(&self, MessagesCount:usize) -> bool {
		MessagesCount >= self.BatchSize
	}
}

impl TauriIPCServer {
	/// Creates a server with empty registries, queues and default permissions.
	pub fn new(app_handle:AppHandle) -> Self {
		dev_log!("ipc", "[TauriIPCServer] Initializing Mountain IPC Server");

		Self {
			app_handle,

			cancel_registry:Arc::new(Mutex::new(HashSet::new())),

			inflight_count:Arc::new(std::sync::atomic::AtomicUsize::new(0)),

			inflight_registry:Arc::new(bbtree::BBTreeMap::new()),

			is_connected:Arc::new(Mutex::new(false)),

			listeners:Arc::new(BBTreeMap::new()),

			message_queue:Arc::new(Mutex::new(Vec::new())),

			permission_manager:Arc::new(PermissionManager::with_defaults()),

			settled_registry:Arc::new(Mutex::new(HashSet::new())),
		}
	}

	/// Marks the server connected, emits `vscode-ipc-status` and drains the
	/// message queue.
	///
	/// # Errors
	/// Returns a string error when the connection-status lock is poisoned or
	/// the status emit fails.
	pub async fn initialize(&self) -> Result<(), String> {
		dev_log!("ipc", "[TauriIPCServer] Setting up IPC listeners");

		// Set up connection status
		{
			let mut is_connected = M!(self.is_connected.lock()
				|> Context("Failed to lock connection status"))?;

			*is_connected = true;
		}

		// Notify Wind that Mountain is ready
		M!(self.SendConnectionStatus(true).await
			|> Context("Failed to send connection status"))?;

		dev_log!("ipc", "[TauriIPCServer] IPC Server initialized successfully");

		// Process any queued messages
		self.ProcessMessageQueue().await;

		Ok(())
	}

	/// Sends `data` on `channel`, queueing it while the connection is down.
	///
	/// # Errors
	/// Returns a string error when the connection-status or queue lock is
	/// poisoned or the emit fails.
	pub async fn send(
		&self,

		channel:&str,

		data:serde_json::Value,
	) -> Result<(), String> {
		SendMessage::Fn(self, channel, data).await
	}

	/// Appends `callback` to the listeners registered for `channel`.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub fn on(
		&self,

		channel:&str,

		callback:ListenerCallback,
	) -> Result<(), String> {
		let _ = self.listeners.update_or_insert(
			channel.to_string(),
			Vec::new(),
			|_, List, _| {
				List.push(callback);
			},
		);

		dev_log!(
			"ipc",
			"[TauriIPCServer] Listener registered for channel: {}",
			channel
		);

		Ok(())
	}

	/// Removes `callback` from the listeners registered for `channel` by
	/// pointer identity, and drops the channel entry when it becomes empty.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub fn off(
		&self,

		channel:&str,

		callback:&ListenerCallback,
	) -> Result<(), String> {
		let Empty = self.listeners.update(channel, |_, channel_listeners| {
			channel_listeners.retain(|cb| {
				!std::ptr::eq(cb as *const _, callback as *const _)
			});

			channel_listeners.is_empty()
		});

		if Empty == Some(true) {
			self.listeners.remove(channel);
		}

		dev_log!(
			"ipc",
			"[TauriIPCServer] Listener removed from channel: {}",
			channel
		);

		Ok(())
	}

	/// Invokes every listener registered for the message's channel; listener
	/// errors and a missing channel are logged.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn IncomingMessage(
		&self,

		Message:TauriIPCMessage,
	) -> Result<(), String> {
		dev_log!(
			"ipc",
			"[TauriIPCServer] Received Message on channel: {}",
			Message.channel
		);

		let Found =
			self.listeners.read(&Message.channel, |_, channel_listeners| {
				for callback in channel_listeners {
					match callback(Message.data.clone()) {
						Err(e) => {
							dev_log!(
								"ipc",
								"error: [TauriIPCServer] Error in listener \
								 for channel {}: {}",
								Message.channel,
								e
							);
						},

						Ok(_) => {},
					}
				}
			});

		if Found.is_none() {
			dev_log!(
				"ipc",
				"[TauriIPCServer] No listeners found for channel: {}",
				Message.channel
			);
		}

		Ok(())
	}

	/// Emits `vscode-ipc-status` with the connection flag.
	async fn SendConnectionStatus(&self, connected:bool) -> Result<(), String> {
		let status = ConnectionStatus { connected };

		M!(self.app_handle.emit("vscode-ipc-status", status)
			|> Context("Failed to emit connection status"))?;

		dev_log!(
			"ipc",
			"[TauriIPCServer] Connection status sent: {}",
			connected
		);

		Ok(())
	}

	/// Emits `vscode-ipc-Message` with `Message`.
	async fn EmitMessage(
		&self,

		Message:&TauriIPCMessage,
	) -> Result<(), String> {
		M!(self.app_handle.emit("vscode-ipc-Message", Message)
			|> Context("Failed to emit Message"))?;

		dev_log!(
			"ipc",
			"[TauriIPCServer] Message emitted on channel: {}",
			Message.channel
		);

		Ok(())
	}

	/// Drains queued messages through `ProcessMessageQueue::Fn`.
	async fn ProcessMessageQueue(&self) { ProcessMessageQueue::Fn(self).await }

	/// Returns the current connection flag.
	///
	/// # Errors
	/// Returns a string error when the connection-status lock is poisoned.
	pub fn GetConnectionStatus(&self) -> Result<bool, String> {
		let guard = M!(self.is_connected.lock()
			|> Context("Failed to get connection status"))?;

		Ok(*guard)
	}

	/// Returns the number of queued messages.
	///
	/// # Errors
	/// Returns a string error when the message-queue lock is poisoned.
	pub fn GetQueueSize(&self) -> Result<usize, String> {
		let guard = M!(self.message_queue.lock()
			|> Context("Failed to get queue size"))?;

		Ok(guard.len())
	}

	/// Clears listeners and the queue and marks the connection disconnected.
	///
	/// # Errors
	/// Returns a string error when the queue or connection-status lock is
	/// poisoned.
	pub fn dispose(&self) -> Result<(), String> { Dispose::Fn(self) }

	/// Validates the channel's required permissions against a security context;
	/// an operation with no required permission returns `Ok(())` without
	/// building a context.
	///
	/// # Errors
	/// Returns the permission error when a required permission is missing.
	pub async fn ValidateMessagePermissions(
		&self,

		Message:&TauriIPCMessage,
	) -> Result<(), String> {
		// Extract operation from channel name
		let operation = Message.channel.replace("mountain_", "");

		// Most operations require no permission: skip the security-context
		// allocation (three Strings, two Vecs) unless one does.
		if PermissionManager::Required_Permissions(&operation).is_empty() {
			return Ok(());
		}

		let context = self.CreateSecurityContext(Message);

		// Validate permission
		self.permission_manager.ValidatePermission(&operation, &context).await
	}

	/// Builds the loopback security context used for permission checks: the
	/// `user` role, no direct permissions and the sender or `"unknown"`.
	fn CreateSecurityContext(
		&self,

		Message:&TauriIPCMessage,
	) -> SecurityContext {
		SecurityContext {
			// IPC connections use the loopback address (localhost only).
			ip_address:"127.0.0.1".to_string(),

			permissions:vec![],

			// Default role assigned to authenticated IPC connections.
			roles:vec!["user".to_string()],

			timestamp:std::time::SystemTime::UNIX_EPOCH
				+ std::time::Duration::from_millis(Message.timestamp),

			user_id:Message.sender.clone().unwrap_or("unknown".to_string()),
		}
	}

	/// Appends `event` to the permission manager's audit log.
	pub async fn LogSecurityEvent(&self, event:SecurityEvent) {
		self.permission_manager.LogSecurityEvent(event).await;
	}

	/// Logs one performance record; no metrics are stored.
	pub async fn RecordPerformanceMetrics(
		&self,

		channel:String,

		duration:std::time::Duration,

		success:bool,
	) {
		// This would integrate with the PerformanceDashboard
		dev_log!(
			"ipc",
			"[TauriIPCServer] Performance recorded - Channel: {}, Duration: \
			 {:?}, Success: {}",
			channel,
			duration,
			success
		);
	}

	/// Returns up to `limit` audit events, newest first.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn GetSecurityAuditLog(
		&self,

		limit:usize,
	) -> Result<Vec<SecurityEvent>, String> {
		Ok(self.permission_manager.GetAuditLog(limit).await)
	}

	/// Gzips `messages` at level 6 and sends them as a base64
	/// `compressed_batch` message on `channel`.
	///
	/// # Errors
	/// Returns a string error when compression, serialization or the send
	/// fails.
	pub async fn SendCompressedBatch(
		&self,

		channel:&str,

		messages:Vec<TauriIPCMessage>,
	) -> Result<(), String> {
		// Configure compressor with balanced settings: level 6 (good
		// compression/speed tradeoff) and batch size 10 (aggregate
		// small messages for efficiency)
		let compressor = MessageCompressor::new(6, 10);

		let compressed_data = M!(compressor.CompressMessages(messages)
			|> Context("Failed to compress batch"))?;

		let batch_message = TauriIPCMessage {
			channel:"compressed_batch".to_string(),

			data:serde_json::Value::String(
				general_purpose::STANDARD.encode(&compressed_data),
			),

			sender:Some("mountain".to_string()),

			timestamp:M!(std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				|> Map(|Each| Each.as_millis() as u64)
				|> Default),
		};

		let Batch = M!(serde_json::to_value(batch_message)
			|> Context("Failed to serialize batch"))?;

		self.send(channel, Batch).await
	}

	/// Decodes a base64 `compressed_batch` payload and dispatches each message
	/// it contains.
	///
	/// # Errors
	/// Returns a string error when the payload is not a string, base64 or
	/// gunzip fails, or dispatch fails.
	pub async fn CompressedBatch(
		&self,

		Message:TauriIPCMessage,
	) -> Result<(), String> {
		let compressed_data_base64 = Message
			.data
			.as_str()
			.ok_or("Compressed batch data must be a string")?;

		let compressed_data = M!(general_purpose::STANDARD
			.decode(compressed_data_base64)
			|> Context("Failed to decode base64"))?;

		let compressor = MessageCompressor::new(6, 10);

		let messages = M!(compressor.DecompressMessages(&compressed_data)
			|> Context("Failed to decompress batch"))?;

		// Process each Message in the batch
		for Message in messages {
			self.IncomingMessage(Message).await?;
		}

		Ok(())
	}

	/// Acquires a handle from a fresh connection pool, sends the message and
	/// releases the handle.
	///
	/// # Errors
	/// Returns a string error when acquiring a connection or the send fails.
	pub async fn SendWithPool(
		&self,

		channel:&str,

		data:serde_json::Value,
	) -> Result<(), String> {
		let pool = Arc::new(ConnectionPool::new(10, Duration::from_secs(30)));

		let Handle = M!(pool.GetConnection().await
			|> Context("Failed to get connection"))?;

		let result = self.send(channel, data).await;

		pool.ReleaseConnection(Handle).await;

		result
	}

	/// Returns statistics from a freshly constructed `ConnectionPool`.
	///
	/// # Errors
	/// Never returns `Err`; the `Result` is retained for callers that propagate
	/// errors.
	pub async fn GetConnectionStats(&self) -> Result<ConnectionStats, String> {
		let pool = Arc::new(ConnectionPool::new(10, Duration::from_secs(30)));

		Ok(pool.GetStats().await)
	}

	/// Encrypts a message on a fresh `SecureMessageChannel` and sends it on
	/// `secure_message`.
	///
	/// # Errors
	/// Returns a string error when channel creation, encryption, serialization
	/// or the send fails.
	pub async fn SendSecure(
		&self,

		channel:&str,

		data:serde_json::Value,
	) -> Result<(), String> {
		let secure_channel = M!(SecureMessageChannel::new()
			|> Context("Failed to create secure channel"))?;

		let Message = TauriIPCMessage {
			channel:channel.to_string(),

			data,

			sender:Some("mountain".to_string()),

			timestamp:M!(std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				|> Map(|Each| Each.as_millis() as u64)
				|> Default),
		};

		let encrypted_message = M!(secure_channel.EncryptMessage(&Message)
			|> Context("Failed to encrypt Message"))?;

		let encrypted_data = M!(serde_json::to_value(encrypted_message)
			|> Context("Failed to serialize encrypted Message"))?;

		self.send("secure_message", encrypted_data).await
	}

	/// Deserialises an encrypted message, decrypts it on a fresh
	/// `SecureMessageChannel` and dispatches it.
	///
	/// # Errors
	/// Returns a string error when deserialization, channel creation,
	/// decryption or dispatch fails.
	pub async fn SecureMessage(
		&self,

		encrypted_data:serde_json::Value,
	) -> Result<(), String> {
		let encrypted_message:EncryptedMessage = M!(serde_json::from_value(encrypted_data)
				|> Context("Failed to deserialize encrypted Message"))?;

		let secure_channel = M!(SecureMessageChannel::new()
			|> Context("Failed to create secure channel"))?;

		let Message = M!(secure_channel.DecryptMessage(&encrypted_message)
			|> Context("Failed to decrypt Message"))?;

		self.IncomingMessage(Message).await
	}

	/// Validates permissions for the message's channel, then dispatches it.
	///
	/// # Errors
	/// Returns a string error when a required permission is missing.
	pub async fn MessageWithPermissions(
		&self,

		Message:TauriIPCMessage,
	) -> Result<(), String> {
		let context = self.CreateSecurityContext(&Message);

		// Extract operation from channel name
		let operation = Message.channel.replace("mountain_", "");

		// Validate permission
		self.permission_manager
			.ValidatePermission(&operation, &context)
			.await?;

		// Process the Message
		self.IncomingMessage(Message).await
	}
}

/// Connection pool for IPC operations: tracks active handles and samples their
/// health.
pub struct ConnectionPool {
	/// Semaphore capacity and the `max_connections` reported by `GetStats`.
	MaxConnections:usize,

	/// Timeout for acquiring a semaphore permit in `GetConnection`.
	ConnectionTimeout:Duration,

	/// Permit source; `GetConnection` acquires one per call.
	Semaphore:Arc<Semaphore>,

	/// Live connection handles keyed by handle id.
	ActiveConnection:Arc<BBTreeMap<String, ConnectionHandle>>,

	/// Health checker shared with the monitoring tasks.
	HealthChecker:Arc<AsyncMutex<ConnectionHealthChecker>>,
}

/// One tracked IPC connection handle.
#[derive(Clone)]
pub struct ConnectionHandle {
	/// Unique handle id (UUID v4).
	pub id:String,

	/// Instant the handle was created.
	pub created_at:std::time::Instant,

	/// Instant of the last health update.
	pub last_used:std::time::Instant,

	/// Health score from 0.0 to 100.0.
	pub health_score:f64,

	/// Consecutive failures since the last success.
	pub error_count:usize,
}

impl ConnectionHandle {
	/// Creates a handle with score 100.0, zero errors and a new UUID.
	pub fn new() -> Self {
		Self {
			created_at:std::time::Instant::now(),

			error_count:0,

			health_score:100.0,

			id:uuid::Uuid::new_v4().to_string(),

			last_used:std::time::Instant::now(),
		}
	}

	/// Updates the score and error count from one operation outcome: +10 points
	/// (capped at 100) and a cleared error count on success, -25 points
	/// (floored at 0) and one more error on failure; stamps `last_used`.
	pub fn UpdateHealth(&mut self, success:bool) {
		if success {
			self.health_score = (self.health_score + 10.0).min(100.0);

			self.error_count = 0;
		} else {
			self.health_score = (self.health_score - 25.0).max(0.0);

			self.error_count += 1;
		}

		self.last_used = std::time::Instant::now();
	}

	/// True while `health_score` is above 50.0 and `error_count` is below 5.
	pub fn IsHealthy(&self) -> bool {
		self.health_score > 50.0 && self.error_count < 5
	}

	/// True while `health_score` is above 0.0 and `error_count` is below 10.
	pub fn IsAlive(&self) -> bool {
		self.health_score > 0.0 && self.error_count < 10
	}
}

impl ConnectionPool {
	/// Creates a pool with the given connection cap and acquire timeout.
	pub fn new(MaxConnections:usize, ConnectionTimeout:Duration) -> Self {
		Self {
			ActiveConnection:Arc::new(BBTreeMap::new()),

			ConnectionTimeout,

			HealthChecker:Arc::new(AsyncMutex::new(
				ConnectionHealthChecker::new(),
			)),

			MaxConnections,

			Semaphore:Arc::new(Semaphore::new(MaxConnections)),
		}
	}

	/// Acquires a permit within the timeout, records a new handle and starts
	/// its health monitor.
	///
	/// # Errors
	/// Returns a string error when the acquire times out or the semaphore is
	/// closed.
	pub async fn GetConnection(&self) -> Result<ConnectionHandle, String> {
		let _permit = M!(timeout(self.ConnectionTimeout, self.Semaphore.acquire())
			.await
			.map_err(|_| "Connection timeout")?
			|> Context("Failed to acquire connection"))?;

		let Handle = ConnectionHandle::new();

		let _ = self.ActiveConnection.insert(Handle.id.clone(), Handle.clone());

		// Start health monitoring for this connection
		self.StartHealthMonitoring(&Handle.id).await;

		Ok(Handle)
	}

	/// Removes the handle from the active map.
	pub async fn ReleaseConnection(&self, Handle:ConnectionHandle) {
		self.ActiveConnection.remove(&Handle.id);
	}

	/// Counts active and healthy handles and reports the available permits.
	pub async fn GetStats(&self) -> ConnectionStats {
		let mut total_connections = 0usize;

		let mut healthy_connections = 0usize;

		let _ = self.ActiveConnection.scan::<String, ()>(.., |_, h| {
			total_connections += 1;

			if h.IsHealthy() {
				healthy_connections += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		ConnectionStats {
			available_permits:self.Semaphore.available_permits(),

			connection_timeout:self.ConnectionTimeout,

			healthy_connections,

			max_connections:self.MaxConnections,

			total_connections,
		}
	}

	/// Removes handles unused for more than 300 seconds or not healthy and
	/// returns the number removed.
	pub async fn CleanUpStaleConnections(&self) -> usize {
		let now = std::time::Instant::now();

		// Stale connections are those unused for 5 minutes (300 seconds)
		let stale_threshold = Duration::from_secs(300);

		let mut stale_ids:Vec<String> = Vec::new();

		let _ = self.ActiveConnection.scan::<String, ()>(.., |Id, Handle| {
			if now.duration_since(Handle.last_used) > stale_threshold
				|| !Handle.IsHealthy()
			{
				stale_ids.push(Id.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let stale_count = stale_ids.len();

		for id in stale_ids {
			self.ActiveConnection.remove(&id);
		}

		stale_count
	}

	/// Starts the monitoring task for `connection_id`.
	async fn StartHealthMonitoring(&self, connection_id:&str) {
		StartHealthMonitoring::Fn(self, connection_id).await
	}
}

/// Stateless health checker for connection handles.
struct ConnectionHealthChecker {}

impl ConnectionHealthChecker {
	/// Creates an empty checker.
	fn new() -> Self { Self {} }

	/// Returns `Handle.IsAlive()`; no network probe and no artificial sleep,
	/// because the caller is an idle background task.
	async fn CheckConnectionHealth(
		&self,

		Handle:&mut ConnectionHandle,
	) -> bool {
		Handle.IsAlive()
	}
}

/// Snapshot of connection pool counters.
#[derive(Debug, Clone, Default)]
pub struct ConnectionStats {
	/// Number of handles currently in the active map.
	pub total_connections:usize,

	/// Number of active handles reporting healthy.
	pub healthy_connections:usize,

	/// Configured pool capacity.
	pub max_connections:usize,

	/// Semaphore permits currently available.
	pub available_permits:usize,

	/// Configured acquire timeout.
	pub connection_timeout:Duration,
}

/// AES-256-GCM and HMAC-SHA256 channel for IPC messages.
pub struct SecureMessageChannel {
	/// AES-256-GCM key used to seal and open messages.
	encryption_key:LessSafeKey,

	/// 32-byte HMAC-SHA256 key used to authenticate ciphertext.
	hmac_key:Vec<u8>,
}

impl SecureMessageChannel {
	/// Generates fresh random AES-256-GCM and HMAC-SHA256 keys.
	///
	/// # Errors
	/// Returns a string error when the system RNG fails or the AES key is
	/// rejected.
	pub fn new() -> Result<Self, String> {
		let rng = SystemRandom::new();

		// Generate encryption key
		let mut encryption_key_bytes = vec![0u8; 32];

		M!(rng.fill(&mut encryption_key_bytes)
			|> Context("Failed to generate encryption key"))?;

		let unbound_key = M!(UnboundKey::new(&AES_256_GCM, &encryption_key_bytes)
			|> Context("Failed to create unbound key"))?;

		let encryption_key = LessSafeKey::new(unbound_key);

		// Generate HMAC key
		let mut hmac_key = vec![0u8; 32];

		M!(rng.fill(&mut hmac_key) |> Context("Failed to generate HMAC key"))?;

		Ok(Self { encryption_key, hmac_key })
	}

	/// Serialises `Message`, seals it with a fresh 12-byte nonce and appends an
	/// HMAC-SHA256 tag over the ciphertext.
	///
	/// # Errors
	/// Returns a string error when serialization, nonce generation or sealing
	/// fails.
	pub fn EncryptMessage(
		&self,

		Message:&TauriIPCMessage,
	) -> Result<EncryptedMessage, String> {
		let serialized_message = M!(serde_json::to_vec(Message)
			|> Context("Failed to serialize Message"))?;

		// Generate nonce
		let mut nonce = [0u8; 12];

		M!(SystemRandom::new().fill(&mut nonce)
			|> Context("Failed to generate nonce"))?;

		// Encrypt Message
		let mut in_out = serialized_message.clone();

		M!(self.encryption_key.seal_in_place_append_tag(
			aead::Nonce::assume_unique_for_key(nonce),

			aead::Aad::empty(),

			&mut in_out,
		)
		|> Context("Encryption failed"))?;

		// Create HMAC
		let hmac_key = hmac::Key::new(hmac::HMAC_SHA256, &self.hmac_key);

		let hmac_tag = hmac::sign(&hmac_key, &in_out);

		Ok(EncryptedMessage {
			ciphertext:in_out,
			hmac_tag:hmac_tag.as_ref().to_vec(),
			nonce:nonce.to_vec(),
		})
	}

	/// Verifies the HMAC, decrypts the ciphertext and deserialises the message.
	///
	/// # Errors
	/// Returns a string error on HMAC mismatch, a non-12-byte nonce, AEAD
	/// failure or bad JSON.
	pub fn DecryptMessage(
		&self,

		encrypted:&EncryptedMessage,
	) -> Result<TauriIPCMessage, String> {
		DecryptMessage::Fn(self, encrypted)
	}

	/// Replaces both keys with a freshly generated pair.
	///
	/// # Errors
	/// Returns a string error when key generation fails.
	pub fn RotateKeys(&mut self) -> Result<(), String> {
		*self = Self::new()?;
		Ok(())
	}
}

/// Encrypted IPC message payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedMessage {
	/// 12-byte AES-GCM nonce.
	nonce:Vec<u8>,

	/// Sealed message bytes including the authentication tag.
	ciphertext:Vec<u8>,

	/// HMAC-SHA256 tag over `ciphertext`.
	hmac_tag:Vec<u8>,
}

/// Tauri command that receives one IPC message from Wind and dispatches it;
/// cancel envelopes are handled before permission validation.
///
/// # Errors
/// Returns a string error when the IPC server is absent or permission
/// validation fails.
#[tauri::command]
pub async fn mountain_ipc_receive_message(
	app_handle:tauri::AppHandle,

	Message:TauriIPCMessage,
) -> Result<(), String> {
	ReceiveMessage::Fn(app_handle, Message).await
}

/// Tauri command handler for Wind to check connection status
///
/// **Command Registration:** Registered in Tauri's invoke_handler
/// Called by Wind using: `app.Handle.invoke('mountain_ipc_get_status')`
///
/// **Response Format:**
/// ```json
/// {
///   "connected": true
/// }
/// ```
///
/// # Errors
/// Returns a string error when the IPC server is absent from app state or its
/// connection-status lock is poisoned.
#[tauri::command]
pub async fn mountain_ipc_get_status(
	app_handle:tauri::AppHandle,
) -> Result<ConnectionStatus, String> {
	match app_handle.try_state::<TauriIPCServer>() {
		Some(ipc_server) => {
			let connected = M!(ipc_server.GetConnectionStatus()
				|> Context("Failed to get connection status"))?;

			Ok(ConnectionStatus { connected })
		},

		None => Err("IPC Server not found in application state".to_string()),
	}
}

/// Security context for permission validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityContext {
	pub user_id:String,

	pub roles:Vec<String>,

	pub permissions:Vec<String>,

	pub ip_address:String,

	pub timestamp:std::time::SystemTime,
}

/// Permission manager for IPC operations
pub struct PermissionManager {
	roles:Arc<BBTreeMap<String, Role>>,

	permissions:Arc<BBTreeMap<String, Permission>>,

	audit_log:Arc<RwLock<std::collections::VecDeque<SecurityEvent>>>,
}

/// Security event for auditing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
	pub event_type:SecurityEventType,

	pub user_id:String,

	pub operation:String,

	pub timestamp:std::time::SystemTime,

	pub details:Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityEventType {
	PermissionDenied,

	AccessGranted,

	ConfigurationChange,

	SecurityViolation,

	PerformanceAnomaly,
}

/// Role definition for RBAC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
	pub name:String,

	pub permissions:Vec<String>,

	pub description:String,
}

/// Permission definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
	pub name:String,

	pub description:String,

	pub category:String,
}

impl PermissionManager {
	pub fn new() -> Self {
		Self {
			audit_log:Arc::new(RwLock::new(std::collections::VecDeque::new())),

			permissions:Arc::new(BBTreeMap::new()),

			roles:Arc::new(BBTreeMap::new()),
		}
	}

	/// A manager with the standard permissions and roles already seeded.
	/// The server keeps one of these for its lifetime instead of building
	/// and seeding a fresh table on every IPC envelope.
	pub fn with_defaults() -> Self {
		let Manager = Self::new();

		Manager.Seed_Defaults();

		Manager
	}

	/// Seed the seven standard permissions and the `user`/`developer`/`admin`
	/// roles. Idempotent: duplicate inserts are ignored.
	pub fn Seed_Defaults(&self) {
		let standard_permissions = [
			("file.read", "Read file operations"),
			("file.write", "Write file operations"),
			("config.read", "Read configuration"),
			("config.update", "Update configuration"),
			("storage.read", "Read storage"),
			("storage.write", "Write storage"),
			("system.external", "Access external system resources"),
		];

		for (name, description) in standard_permissions {
			let _ = self.permissions.insert(
				name.to_string(),
				Permission {
					category:"standard".to_string(),
					description:description.to_string(),
					name:name.to_string(),
				},
			);
		}

		let standard_roles = [
			("user", vec!["file.read", "config.read", "storage.read"]),
			(
				"developer",
				vec![
					"file.read",
					"file.write",
					"config.read",
					"storage.read",
					"storage.write",
				],
			),
			(
				"admin",
				vec![
					"file.read",
					"file.write",
					"config.read",
					"config.update",
					"storage.read",
					"storage.write",
					"system.external",
				],
			),
		];

		for (name, role_permissions) in standard_roles {
			let _ = self.roles.insert(
				name.to_string(),
				Role {
					description:format!(
						"{} role with standard permissions",
						name
					),
					name:name.to_string(),
					permissions:role_permissions
						.iter()
						.map(|p| p.to_string())
						.collect(),
				},
			);
		}
	}

	/// Validate permission for an operation
	pub async fn ValidatePermission(
		&self,

		operation:&str,

		context:&SecurityContext,
	) -> Result<(), String> {
		ValidatePermission::Fn(self, operation, context).await
	}

	/// The permissions an operation requires, or an empty slice when none.
	/// A static table: the check runs on every envelope and most operations
	/// need no permission at all.
	pub(crate) fn Required_Permissions(
		operation:&str,
	) -> &'static [&'static str] {
		match operation {
			Store::Vocabulary::IPC::File_Write
			| Store::Vocabulary::IPC::File_Delete => &["file.write"],

			Store::Vocabulary::IPC::Configuration_Update => &["config.update"],

			Store::Vocabulary::IPC::Storage_Set => &["storage.write"],

			Store::Vocabulary::IPC::Native_Open_External => {
				&["system.external"]
			},

			// Operations not in the mapping require no special permissions by
			// default
			_ => &[],
		}
	}

	/// Get permissions for a role
	async fn GetRolePermissions(&self, role_name:&str) -> Vec<String> {
		M!(self
			.roles
			.read(role_name, |_, role| role.permissions.clone())
			|> Default)
	}

	/// Log security event
	pub async fn LogSecurityEvent(&self, event:SecurityEvent) {
		let mut audit_log = self.audit_log.write().await;

		audit_log.push_back(event);

		// Keep only last 1000 events
		if audit_log.len() > 1000 {
			audit_log.pop_front();
		}
	}

	/// Get security audit log
	pub async fn GetAuditLog(&self, limit:usize) -> Vec<SecurityEvent> {
		let audit_log = self.audit_log.read().await;

		audit_log.iter().rev().take(limit).cloned().collect()
	}

	/// Initialize default roles and permissions
	pub async fn InitializeDefaults(&self) {
		InitializeDefaults::Fn(self).await
	}
}
