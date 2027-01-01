//! # LibraryMountain::IPC::StatusReporter::Health::ServiceStatus: service lifecycle enum
//!
//! ## Contract
//!
//! - Declares `HealthServiceStatus`: lifecycle state of a discovered service: `Running`,
//!   `Degraded`, `Stopped` or `Error`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only enum;
//!   `Reporter::Discover::Service` currently reports `Running` for all five
//!   core services.

/// Lifecycle state of a discovered service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthServiceStatus {

	/// Service is running normally.
	Running,

	/// Service is running in a degraded state.
	Degraded,

	/// Service is stopped.
	Stopped,

	/// Service reported an error.
	Error,
}

use serde::{Deserialize, Serialize};
