//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Record: lockfile record
//!
//! ## Contract
//!
//! - `LockRecordRow`: JSON record `{ pid, port, token }` published by the
//!   primary instance; `pid` is the recorded primary PID used for liveness
//!   gating (`Lock::ProcessAlive::Fn`), `port` is the loopback TCP port and
//!   `token` is the handshake secret that still proves ownership.
//!
//! ## Limits
//!
//! - Carries data only; `Read`/`Publish` own the file I/O.

/// The lockfile record published by the primary instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockRecordRow {
	/// Process id of the primary; a dead PID marks the lockfile stale.
	pub pid: u32,

	/// Loopback TCP port the primary accepts forwarded argv on.
	pub port: u16,

	/// Random handshake token; a local client must present it.
	pub token: String,
}

use serde::{Deserialize, Serialize};
