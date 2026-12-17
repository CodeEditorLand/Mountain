//! # Mountain::IPC::StatusReporter::ServiceStatus: service lifecycle enum
//!
//! ## What this is
//!
//! Lifecycle state of a discovered Mountain service: `Running`, `Degraded`,
//! `Stopped` or `Error`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	Running,

	Degraded,

	Stopped,

	Error,
}
