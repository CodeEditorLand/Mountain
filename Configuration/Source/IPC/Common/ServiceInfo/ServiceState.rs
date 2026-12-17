//! # Mountain::IPC::Common::ServiceInfo::ServiceState
//!
//! ## What this is
//!
//! Lifecycle state of a service: `Running`, `Degraded`, `Stopped`, `Error`,
//! `Starting`, `ShuttingDown`; `IsOperational` covers the three states a
//! caller can still send work to (Running/Degraded/Starting).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	Running,

	Degraded,

	Stopped,

	Error,

	Starting,

	ShuttingDown,
}

impl Enum {
	pub fn IsOperational(&self) -> bool {
		matches!(self, Enum::Running | Enum::Degraded | Enum::Starting)
	}
}
