//! # LibraryMountain::IPC::TauriIPCServer: Mountain<->Wind IPC bridge
//!
//! ## Contract
//!
//! - Declares the `Server` category (`TauriIPCMessage`, `ConnectionStatus`,
//!   `TauriIPCServer`, `ListenerCallback`, the `mountain_ipc_*` commands),
//!   the `Compression` category (`MessageCompressor`, `CompressionRatio`),
//!   the `Connection` category (`ConnectionPool`, `ConnectionHandle`,
//!   `ConnectionStats`, `ConnectionHealthChecker`), the `Security` category
//!   (`SecureMessageChannel`, `EncryptedMessage`, `SecurityContext`,
//!   `PermissionManager`, `SecurityEvent`, `SecurityEventType`, `Role`,
//!   `Permission`), the `Message` category (`DecryptMessage`, `Dispose`,
//!   `InitializeDefaults`, `ProcessMessageQueue`, `SendMessage`,
//!   `StartHealthMonitoring` and `ValidatePermission`) and the direct child
//!   module `ReceiveMessage`.
//! - `Compression::CompressionRatio::Fn() -> f64`: uncompressed bytes divided
//!   by compressed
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
//!
//! ## Categories
//!
//! - `Message` groups the message-envelope helpers: `DecryptMessage`, `Dispose`,
//!   `InitializeDefaults`, `ProcessMessageQueue`, `SendMessage`,
//!   `StartHealthMonitoring` and `ValidatePermission`.
//! - `Server` groups `TauriIPCMessage`, `ConnectionStatus`, `ListenerCallback`,
//!   `TauriIPCServer`, `MountainIpcReceiveMessage` and `MountainIpcGetStatus`.
//! - `Compression` groups `MessageCompressor`, `CompressionRatio`,
//!   `CompressedBytes` and `UncompressedBytes`.
//! - `Connection` groups `ConnectionPool`, `ConnectionHandle`,
//!   `ConnectionStats` and `ConnectionHealthChecker`.
//! - `Security` groups `SecureMessageChannel`, `EncryptedMessage`,
//!   `SecurityContext`, `PermissionManager`, `SecurityEvent`,
//!   `SecurityEventType`, `Role` and `Permission`.
//!
//! `Message` is public and re-exported at this root, so every original path
//! (`TauriIPCServer::<Child>`) remains valid; `ReceiveMessage` stays a direct
//! child because it owns the `RegistryLimit`, `RegistryKey`, `BoundRegistry`,
//! `IsCancelMessage` and `CorrelationIDOf` child modules.
//!
//! Schema index: this file declares its categories and direct child and holds
//! no definition of its own.

pub mod Compression;

pub mod Connection;

pub mod Message;

pub mod ReceiveMessage;

pub mod Security;

pub mod Server;

pub use Message::*;
