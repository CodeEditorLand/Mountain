//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceState: service lifecycle states
//!
//! ## Contract
//!
//! - `IsOperational() -> bool`: `true` for `Running`, `Degraded` and
//!   `Starting`, `false` for `Stopped`, `Error` and `ShuttingDown`.
//! - `MUST` serialise and deserialise as a plain enum of the six variant names.
//!
//! ## Limits
//!
//! - No transition validation: any variant can be assigned in any order.
//! - It is a plain serializable enum and carries no timestamps or reasons.

pub mod IsOperational;

/// Lifecycle state of a registered service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceInfoServiceStateEnum {

	/// Service is running normally.
	Running,

	/// Service is running with reduced health.
	Degraded,

	/// Service is stopped.
	Stopped,

	/// Service is in an error state.
	Error,

	/// Service is starting up.
	Starting,

	/// Service is shutting down.
	ShuttingDown,
}

use serde::{Deserialize, Serialize};
