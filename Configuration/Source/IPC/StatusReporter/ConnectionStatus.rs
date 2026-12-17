//! # Mountain::IPC::StatusReporter::ConnectionStatus
//!
//! ## What this is
//!
//! Connectivity slice of `IPCStatusReport::Struct`: whether the IPC server is
//! reachable, last heartbeat and current connection duration.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub is_connected:bool,

	pub last_heartbeat:u64,

	pub connection_duration:u64,
}
