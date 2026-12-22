//! # LibraryMountain::Vine::Client: Vine client atoms
//!
//! ## Contract
//!
//! - Declares the Vine client children: `CheckSideCarHealth`,
//!   `ConnectToSideCar`, `DisconnectFromSideCar`, `IsClientConnected`,
//!   `IsShuttingDown`, `MarkShutdown`, `PublishNotification`,
//!   `PublishNotificationFromMux`, `SendNotification`, `SendRequest`,
//!   `SubscribeNotifications`, `SubscriberCount`, `TryConnectSingle` and
//!   `WaitForClientConnection`. Shared client state is reached directly at
//!   `Vine::Client::Shared` (no Mountain facade).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one client
//!   operation or placeholder.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Checks the health of a sidecar connection.
pub mod CheckSideCarHealth;

/// Establishes a gRPC connection to a sidecar.
pub mod ConnectToSideCar;

/// Disconnects an active gRPC connection to a sidecar.
pub mod DisconnectFromSideCar;

/// Reports whether a sidecar client is connected.
pub mod IsClientConnected;

/// Reports whether the client is marked for shutdown.
pub mod IsShuttingDown;

/// Marks the Vine client for shutdown.
pub mod MarkShutdown;

/// Fans out one outgoing notification frame on Vine's broadcast channel.
pub mod PublishNotification;

/// Fans out a multiplexer notification frame (delegates to
/// PublishNotification).
pub mod PublishNotificationFromMux;

/// Sends a fire-and-forget notification to the sidecar.
pub mod SendNotification;

/// Sends a request to the sidecar and awaits a response.
pub mod SendRequest;

/// Subscribes to the notification broadcast channel.
pub mod SubscribeNotifications;

/// Reports the number of active broadcast subscribers.
pub mod SubscriberCount;

/// Attempts a single gRPC connection without retry.
pub mod TryConnectSingle;

/// Blocks until the sidecar client establishes a connection.
pub mod WaitForClientConnection;
