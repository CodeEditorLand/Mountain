//! # LibraryMountain::Vine::Client::Connection: sidecar connection atoms
//!
//! ## Contract
//!
//! - Declares the connection children: `CheckSideCarHealth`,
//!   `ConnectToSideCar`, `DisconnectFromSideCar`, `IsClientConnected`,
//!   `TryConnectSingle` and `WaitForClientConnection`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one connection
//!   operation.

/// Checks the health of a sidecar connection.
pub mod CheckSideCarHealth;

/// Establishes a gRPC connection to a sidecar.
pub mod ConnectToSideCar;

/// Disconnects an active gRPC connection to a sidecar.
pub mod DisconnectFromSideCar;

/// Reports whether a sidecar client is connected.
pub mod IsClientConnected;

/// Attempts a single gRPC connection without retry.
pub mod TryConnectSingle;

/// Blocks until the sidecar client establishes a connection.
pub mod WaitForClientConnection;
