//! # Mountain::Vine: gRPC communication
//!
//! ## What this is
//!
//! Bidirectional gRPC protocol between Mountain and sidecars (Cocoon): the
//! `MountainService` side processes sidecar requests/notifications and the
//! `CocoonService` side sends them, all Protocol Buffers serialised with 4 MB
//! message limits, method whitelisting, health checks and reconnection. It
//! declares `Client` (connection-pooled gRPC client), `Error` and `Server`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   client and server.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// gRPC client for connecting to Cocoon services.
pub mod Client;

/// Error types for Vine operations.
/// gRPC server implementations for Mountain services.
pub mod Server;
