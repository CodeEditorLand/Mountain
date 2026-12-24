//! # LibraryMountain::Vine::Client: Vine client atoms
//!
//! ## Contract
//!
//! - Declares the Vine client categories: `Connection` (connect, disconnect,
//!   health and readiness), `Dispatch` (request/notification fan-out) and
//!   `Lifecycle` (shutdown flag and subscriber count). Shared client state is
//!   reached directly at `Vine::Client::State::Shared` (no Mountain facade).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one client
//!   operation or placeholder.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Connection pool operations, health checks and readiness waits.
pub mod Connection;

/// Request/notification dispatch and the notification broadcast.
pub mod Dispatch;

/// Shutdown flag and broadcast subscriber count.
pub mod Lifecycle;
