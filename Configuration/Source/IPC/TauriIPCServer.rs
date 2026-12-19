//! # Mountain::IPC::TauriIPCServer
//!
//! ## What this is
//!
//! Central Mountain↔Wind IPC bridge: `TauriIPCServer` owns connection state,
//! subscription/command maps, permission checks, message compression (gzip),
//! secure channels and a message cache, and dispatches through
//! `WindServiceHandlers::DispatchMatch`; exposes `mountain_ipc_invoke`,
//! `mountain_ipc_receive_message`, `mountain_ipc_get_status` and subscription
//! commands; declares child modules `ReceiveMessage`, `Types` and friends.
//!
//! ## What it refuses
//!
//! - Unknown servers/methods and denied permissions: error responses; oversized
//!   or invalid payloads are rejected before dispatch.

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

/// IPC Message structure matching Wind's ITauriIPCMessage interface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TauriIPCMessage {
	pub channel:String,

	pub data:serde_json::Value,

	pub sender:Option<String>,

	pub timestamp:u64,
}

/// Connection status Message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
	pub connected:bool,
}

/// Listener callback type
type ListenerCallback =
	Box<dyn Fn(serde_json::Value) -> Result<(), String> + Send + Sync>;

/// Mountain's IPC Server counterpart to Wind's TauriIPCServer
#[derive(Clone)]
pub struct TauriIPCServer {
	app_handle:AppHandle,

	listeners:Arc<BBTreeMap<String, Vec<ListenerCallback>>>,

	is_connected:Arc<Mutex<bool>>,

	message_queue:Arc<Mutex<Vec<TauriIPCMessage>>>,

	// D27: per-server cancel/settle registry, keyed by (channel, correlation
	// id). Replaces the process-global statics formerly in ReceiveMessage.rs
	// so a caller-supplied id collision in one channel cannot suppress a
	// completion in another. Arc-backed so clones of the managed server share
	// one registry.
	pub(crate) cancel_registry:Arc<Mutex<HashSet<(String, String)>>>,

	pub(crate) settled_registry:Arc<Mutex<HashSet<(String, String)>>>,

	// Correlation id -> admitted request, shared with `IPC::Cancellation`.
	// `ReceiveMessage` writes it on a `Cancel` envelope, `mountain_ipc_invoke`
	// writes it at admission and removes it on return. Arc-backed so clones of
	// the managed server share one table, exactly like the two registries
	// above.
	pub(crate) inflight_registry:crate::IPC::Cancellation::Registry,

	// Number of entries in `inflight_registry`. The sync `bbtree::BBTreeMap`
	// has no `len()`, and scanning the tree on every correlated request was
	// O(in-flight).
	pub(crate) inflight_count:Arc<std::sync::atomic::AtomicUsize>,

	// One permission table for the server's lifetime. Constructing and
	// seeding a fresh `PermissionManager` on every envelope allocated ~30
	// strings per message.
	pub(crate) permission_manager:Arc<PermissionManager>,
}

/// Bytes before and after gzip in `MessageCompressor`, read by the status
/// reporter's `compression_ratio`.
static COMPRESSED_BYTES:AtomicU64 = AtomicU64::new(0);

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

/// Message compression utility for optimizing IPC Message transfer
pub struct MessageCompressor {
	CompressionLevel:u32,

	BatchSize:usize,
}

impl MessageCompressor {
	/// Create a new Message compressor with specified parameters
	pub fn new(CompressionLevel:u32, BatchSize:usize) -> Self {
		Self { CompressionLevel, BatchSize }
	}

	/// Compress messages using Gzip for efficient transfer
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

	/// Decompress messages from compressed data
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

	/// Check if messages should be batched for compression
	pub fn ShouldBatch(&self, MessagesCount:usize) -> bool {
		MessagesCount >= self.BatchSize
	}
}

impl TauriIPCServer {
	/// Create a new Tauri IPC Server instance
	pub fn new(app_handle:AppHandle) -> Self {
		dev_log!("ipc", "[TauriIPCServer] Initializing Mountain IPC Server");

		Self {
			app_handle,

			listeners:Arc::new(BBTreeMap::new()),

			is_connected:Arc::new(Mutex::new(false)),

			message_queue:Arc::new(Mutex::new(Vec::new())),

			cancel_registry:Arc::new(Mutex::new(HashSet::new())),

			settled_registry:Arc::new(Mutex::new(HashSet::new())),

			inflight_registry:Arc::new(bbtree::BBTreeMap::new()),

			inflight_count:Arc::new(std::sync::atomic::AtomicUsize::new(0)),

			permission_manager:Arc::new(PermissionManager::with_defaults()),
		}
	}

	/// Initialize the IPC server and set up event listeners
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

	/// Send a Message to the Wind frontend
	pub async fn send(
		&self,

		channel:&str,

		data:serde_json::Value,
	) -> Result<(), String> {
		SendMessage::Fn(self, channel, data).await
	}

	/// Register a listener for incoming messages from Wind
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

	/// Remove a listener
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

	/// Handle incoming messages from Wind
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

	/// Send connection status to Wind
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

	/// Emit a Message to Wind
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

	/// Process queued messages
	async fn ProcessMessageQueue(&self) { ProcessMessageQueue::Fn(self).await }

	/// Get connection status
	pub fn GetConnectionStatus(&self) -> Result<bool, String> {
		let guard = M!(self.is_connected.lock()
			|> Context("Failed to get connection status"))?;

		Ok(*guard)
	}

	/// Get queued Message count
	pub fn GetQueueSize(&self) -> Result<usize, String> {
		let guard = M!(self.message_queue.lock()
			|> Context("Failed to get queue size"))?;

		Ok(guard.len())
	}

	/// Cleanup resources
	pub fn dispose(&self) -> Result<(), String> { Dispose::Fn(self) }

	/// Advanced: Validate Message permissions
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

	/// Advanced: Create security context from Message
	fn CreateSecurityContext(
		&self,

		Message:&TauriIPCMessage,
	) -> SecurityContext {
		SecurityContext {
			user_id:Message.sender.clone().unwrap_or("unknown".to_string()),

			// Default role assigned to authenticated IPC connections
			roles:vec!["user".to_string()],

			permissions:vec![],

			// IPC connections use loopback address for security (localhost
			// only)
			ip_address:"127.0.0.1".to_string(),

			timestamp:std::time::SystemTime::UNIX_EPOCH
				+ std::time::Duration::from_millis(Message.timestamp),
		}
	}

	/// Advanced: Log security event
	pub async fn LogSecurityEvent(&self, event:SecurityEvent) {
		self.permission_manager.LogSecurityEvent(event).await;
	}

	/// Advanced: Record performance metrics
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

	/// Advanced: Get security audit log
	pub async fn GetSecurityAuditLog(
		&self,

		limit:usize,
	) -> Result<Vec<SecurityEvent>, String> {
		Ok(self.permission_manager.GetAuditLog(limit).await)
	}

	/// Send compressed Message batch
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

	/// Handle compressed batch Message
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

	/// Send Message using connection pool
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

	/// Get connection pool statistics
	pub async fn GetConnectionStats(&self) -> Result<ConnectionStats, String> {
		let pool = Arc::new(ConnectionPool::new(10, Duration::from_secs(30)));

		Ok(pool.GetStats().await)
	}

	/// Send encrypted Message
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

	/// Handle encrypted Message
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

	/// Handle Message with permission validation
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

/// Connection pool for IPC operations - manages concurrent connections
/// efficiently
///
/// **Purpose:** Prevents connection exhaustion by pooling connections and
/// reusing them **Features:** Health monitoring, automatic cleanup,
/// configurable timeouts
pub struct ConnectionPool {
	MaxConnections:usize,

	ConnectionTimeout:Duration,

	Semaphore:Arc<Semaphore>,

	ActiveConnection:Arc<BBTreeMap<String, ConnectionHandle>>,

	HealthChecker:Arc<AsyncMutex<ConnectionHealthChecker>>,
}

/// Handle representing an active connection
#[derive(Clone)]
pub struct ConnectionHandle {
	pub id:String,

	pub created_at:std::time::Instant,

	pub last_used:std::time::Instant,

	pub health_score:f64,

	pub error_count:usize,
}

impl ConnectionHandle {
	/// Create a new connection Handle with health monitoring
	pub fn new() -> Self {
		Self {
			id:uuid::Uuid::new_v4().to_string(),

			created_at:std::time::Instant::now(),

			last_used:std::time::Instant::now(),

			health_score:100.0,

			error_count:0,
		}
	}

	/// Update health score based on operation success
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

	/// Check if connection is healthy
	pub fn IsHealthy(&self) -> bool {
		self.health_score > 50.0 && self.error_count < 5
	}

	/// Check if connection is alive (non-degraded, not expired).
	pub fn IsAlive(&self) -> bool {
		self.health_score > 0.0 && self.error_count < 10
	}
}

impl ConnectionPool {
	/// Create a new connection pool with specified parameters
	pub fn new(MaxConnections:usize, ConnectionTimeout:Duration) -> Self {
		Self {
			MaxConnections,

			ConnectionTimeout,

			Semaphore:Arc::new(Semaphore::new(MaxConnections)),

			ActiveConnection:Arc::new(BBTreeMap::new()),

			HealthChecker:Arc::new(AsyncMutex::new(
				ConnectionHealthChecker::new(),
			)),
		}
	}

	/// Get a connection Handle from the pool with timeout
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

	/// Release a connection Handle back to the pool
	pub async fn ReleaseConnection(&self, Handle:ConnectionHandle) {
		self.ActiveConnection.remove(&Handle.id);

		// The permit is released when dropped
	}

	/// Get connection statistics for monitoring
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
			total_connections,

			healthy_connections,

			max_connections:self.MaxConnections,

			available_permits:self.Semaphore.available_permits(),

			connection_timeout:self.ConnectionTimeout,
		}
	}

	/// Clean up stale connections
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

	/// Start health monitoring for a connection
	async fn StartHealthMonitoring(&self, connection_id:&str) {
		StartHealthMonitoring::Fn(self, connection_id).await
	}
}

/// Connection health checker
struct ConnectionHealthChecker {}

impl ConnectionHealthChecker {
	fn new() -> Self { Self {} }

	/// Check connection health - returns true if the connection handle has a
	/// live channel. No artificial sleep; this is called from an idle
	/// background task so latency doesn't matter.
	async fn CheckConnectionHealth(
		&self,

		Handle:&mut ConnectionHandle,
	) -> bool {
		Handle.IsAlive()
	}
}

/// Connection statistics
#[derive(Debug, Clone, Default)]
pub struct ConnectionStats {
	pub total_connections:usize,

	pub healthy_connections:usize,

	pub max_connections:usize,

	pub available_permits:usize,

	pub connection_timeout:Duration,
}

/// Secure Message channel with encryption and authentication
pub struct SecureMessageChannel {
	encryption_key:LessSafeKey,

	hmac_key:Vec<u8>,
}

impl SecureMessageChannel {
	/// Create a new secure channel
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

	/// Encrypt and authenticate a Message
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
			nonce:nonce.to_vec(),
			ciphertext:in_out,
			hmac_tag:hmac_tag.as_ref().to_vec(),
		})
	}

	/// Decrypt and verify a Message
	pub fn DecryptMessage(
		&self,

		encrypted:&EncryptedMessage,
	) -> Result<TauriIPCMessage, String> {
		DecryptMessage::Fn(self, encrypted)
	}

	/// Rotate encryption keys
	pub fn RotateKeys(&mut self) -> Result<(), String> {
		*self = Self::new()?;
		Ok(())
	}
}

/// Encrypted Message structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedMessage {
	nonce:Vec<u8>,

	ciphertext:Vec<u8>,

	hmac_tag:Vec<u8>,
}

/// Advanced permission-based IPC Message handler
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
			roles:Arc::new(BBTreeMap::new()),

			permissions:Arc::new(BBTreeMap::new()),

			audit_log:Arc::new(RwLock::new(std::collections::VecDeque::new())),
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
					name:name.to_string(),
					description:description.to_string(),
					category:"standard".to_string(),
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
					name:name.to_string(),
					permissions:role_permissions
						.iter()
						.map(|p| p.to_string())
						.collect(),
					description:format!(
						"{} role with standard permissions",
						name
					),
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
